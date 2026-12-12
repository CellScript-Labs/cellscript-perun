//! Isolation boundary for the upstream Molecule 0.8 and Solidity encoders.
//! Only bytes cross into the current CKB transaction builder.
use alloy_sol_types::SolValue;
use perun_common::{
    cfalse, ctrue,
    perun_types::*,
    sig::ethereum_message_hash,
    sol::{convert_ckb_state, convert_params},
};
use perun_types::{
    packed::{Byte32, OutPoint},
    prelude::*,
};
use sha3::{Digest, Keccak256};

const UNIT: u64 = 100_000_000;

pub struct Ledger {
    pub args: Vec<u8>,
    pub id: [u8; 32],
}

impl Ledger {
    pub fn new(keys: [[u8; 33]; 2], owners: [[u8; 32]; 2], token: &[u8], funds: &[u8], channel: &[u8], nonce: [u8; 32]) -> Self {
        let participant = |i: usize| {
            Participant::new_builder()
                .payment_script_hash(owners[i].pack())
                .payment_min_capacity((61 * UNIT).pack())
                .unlock_script_hash(owners[i].pack())
                .pub_key(SEC1EncodedPubKey::from_slice(&keys[i]).unwrap())
                .build()
        };
        let params = ChannelParameters::new_builder()
            .party_a(participant(0))
            .party_b(participant(1))
            .nonce(nonce.pack())
            .challenge_duration(86_400_000u64.pack())
            .is_ledger_channel(ctrue!())
            .is_virtual_channel(cfalse!())
            .build();
        let id = Keccak256::digest(convert_params(&params).abi_encode()).into();
        // Both arms select the same VM version through data2.
        let args = ChannelConstants::new_builder()
            .params(params)
            .pfls_code_hash(Byte32::from_slice(funds).unwrap())
            .pfls_hash_type(4u8.into())
            .pfls_min_capacity((73 * UNIT).pack())
            .pcls_code_hash(Byte32::from_slice(channel).unwrap())
            .pcls_hash_type(4u8.into())
            .thread_token(ChannelToken::new_builder().out_point(OutPoint::from_slice(token).unwrap()).build())
            .build()
            .as_slice()
            .to_vec();
        Self { args, id }
    }

    fn state(&self, version: u64, is_final: bool) -> ChannelState {
        let balances = if is_final { [150 * UNIT, 250 * UNIT] } else { [200 * UNIT, 200 * UNIT] };
        let row = AnyBalances::new_builder()
            .set(AnyBalancesUnion::CKByteDistribution(CKByteDistribution::from_array(balances)))
            .build();
        let assets = Allocation::new_builder().push(row).build();
        ChannelState::new_builder()
            .channel_id(self.id.pack())
            .balances(Balances::new_builder().assets(assets).build())
            .version(version.pack())
            .is_final(if is_final { ctrue!() } else { cfalse!() })
            .build()
    }

    pub fn data(&self, funded: bool, version: u64) -> Vec<u8> {
        ChannelStatus::new_builder()
            .state(self.state(version, false))
            .funded(if funded { ctrue!() } else { cfalse!() })
            .disputed(cfalse!())
            .vc_disputed(cfalse!())
            .build()
            .as_slice()
            .to_vec()
    }

    pub fn digest(&self) -> [u8; 32] {
        ethereum_message_hash(&convert_ckb_state(&self.state(1, true)).abi_encode())
    }

    pub fn close(&self, sigs: &[Vec<u8>; 2]) -> Vec<u8> {
        let close =
            Close::new_builder().state(self.state(1, true)).sig_a(sigs[0].clone().pack()).sig_b(sigs[1].clone().pack()).build();
        ChannelWitness::new_builder().set(ChannelWitnessUnion::Close(close)).build().as_slice().to_vec()
    }
}

pub fn fund() -> Vec<u8> {
    ChannelWitness::new_builder().set(ChannelWitnessUnion::Fund(Fund::default())).build().as_slice().to_vec()
}
