//! One native CKB asset. Both parties sign the final distribution off chain.
use super::*;
use perun_common::error::Error as ContractError;

pub const START: [u64; 3] = [1502, 402, 402];

fn script(code: &str, args: &[u8]) -> Value {
    json!({"code_hash":code,"hash_type":"data2","args":hex0x(args)})
}
fn hash(value: &Value) -> Result<[u8; 32]> {
    let s: ckb_jsonrpc_types::Script = serde_json::from_value(value.clone())?;
    Ok(packed::Script::from(s).calc_script_hash().as_slice().try_into()?)
}
pub struct Trial<'a> {
    pub engine: &'a Value,
    pub deployment: &'a Value,
    pub base: &'a str,
    pub codes: &'a [String],
    pub participants: [PublicKey; 3],
    pub owners: [Value; 3],
    pub nonce: [u8; 32],
}
pub struct Arm<'a> {
    pub trial: &'a Trial<'a>,
    pub ledger: abi::Ledger,
    pub start: u64,
    pub funds: Value,
    pub channel: Value,
    pub funds_index: usize,
    pub channel_index: usize,
    pub type_index: usize,
}

impl Trial<'_> {
    pub fn arm(&self, translated: bool) -> Result<Arm<'_>> {
        let start = ENGINE as u64 + if translated { 3 } else { 0 };
        let token = packed::OutPoint::new(packed_tx(&self.deployment["tx"])?.calc_tx_hash(), start as u32);
        let funds_index = if translated { 3 } else { 2 };
        let channel_index = if translated { 4 } else { 0 };
        let type_index = if translated { 5 } else { 1 };
        let ledger = abi::Ledger::new(
            [self.participants[0].serialize(), self.participants[1].serialize()],
            [hash(&self.owners[0])?, hash(&self.owners[1])?],
            token.as_slice(),
            &decode_hex(&self.codes[funds_index])?,
            &decode_hex(&self.codes[channel_index])?,
            self.nonce,
        );
        let mut channel = output(1000 * SHANNONS, &script(&self.codes[channel_index], &[]));
        channel["type"] = script(&self.codes[type_index], &ledger.args);
        let funds = script(&self.codes[funds_index], &hash(&channel["type"])?);
        Ok(Arm { trial: self, ledger, start, funds, channel, funds_index, channel_index, type_index })
    }
    pub fn run(&self, net: &CkbDevnet, keys: &[SecretKey; 3], translated: bool) -> Result<Value> {
        let a = self.arm(translated)?;
        let mut rejected = vec![];
        let mut reject = |name: &str, tx: Value, source: &str, code: usize, exit: i64| -> Result<()> {
            let result = net.dry_run_rejects(&tx, name, Some(source), Some(&self.codes[code]), Some(exit))?;
            rejected.push(json!({"tx":tx,"result":result}));
            Ok(())
        };
        use ContractError::*;
        let mut bad = a.open(1)?;
        sign(&mut bad, 0, &keys[0])?;
        reject("nonzero start version", bad, "Outputs[0].Type", a.type_index, StartWithNonZeroVersion as i64)?;
        let mut tx = a.open(0)?;
        sign(&mut tx, 0, &keys[0])?;
        let opened = commit(net, &tx, "open ledger")?;
        let mut short = a.fund(&opened, 1, 199)?;
        sign(&mut short, 1, &keys[1])?;
        reject("short second funding", short, "Inputs[0].Type", a.type_index, OwnFundingNotInOutputs as i64)?;
        let mut outside = a.fund(&opened, 2, 200)?;
        sign(&mut outside, 1, &keys[2])?;
        reject("nonparticipant", outside, "Inputs[0].Lock", a.channel_index, NotParticipant as i64)?;
        let mut tx = a.fund(&opened, 1, 200)?;
        sign(&mut tx, 1, &keys[1])?;
        let funded = commit(net, &tx, "second funding")?;
        reject("funds without channel", a.alone(&opened)?, "Inputs[0].Lock", a.funds_index, PCTSNotFound as i64)?;
        let msg = Message::from_digest(a.ledger.digest());
        let sigs = [keys[0], keys[1]].map(|k| Secp256k1::new().sign_ecdsa(&msg, &k).serialize_der().to_vec());
        let swapped = [sigs[1].clone(), sigs[0].clone()];
        let mut wrong = a.close(&opened, &funded, &swapped, 250)?;
        sign(&mut wrong, 1, &keys[0])?;
        reject("reversed state signatures", wrong, "Inputs[0].Type", a.type_index, SignatureVerificationError as i64)?;
        let mut short = a.close(&opened, &funded, &sigs, 249)?;
        sign(&mut short, 1, &keys[0])?;
        reject("short settlement", short, "Inputs[0].Type", a.type_index, NotAllPaid as i64)?;
        let mut tx = a.close(&opened, &funded, &sigs, 250)?;
        sign(&mut tx, 1, &keys[0])?;
        let closed = commit(net, &tx, "cooperative close")?;
        Ok(json!({"opened":opened,"funded":funded,"closed":closed,"rejected":rejected,
            "id":hex0x(&a.ledger.id),"state_digest":hex0x(&a.ledger.digest()),"signatures":sigs.map(|s|hex0x(&s))}))
    }
}

impl Arm<'_> {
    fn deps(&self, indices: &[usize]) -> Result<Vec<Value>> {
        let mut out = vec![dep(self.trial.base, 1), dep(self.trial.base, 3)];
        for &i in indices {
            out.push(dep(committed_transaction_hash(self.trial.deployment)?, i as u64));
        }
        if self.type_index == 5 {
            out.push(dep(committed_transaction_hash(self.trial.engine)?, 0));
        }
        Ok(out)
    }
    pub fn open(&self, version: u64) -> Result<Value> {
        transaction(
            &[input(self.trial.deployment, self.start)],
            vec![self.channel.clone(), output(200 * SHANNONS, &self.funds), output(301 * SHANNONS, &self.trial.owners[0])],
            vec![hex0x(&self.ledger.data(false, version)), "0x".into(), "0x".into()],
            self.deps(&[self.type_index])?,
            vec!["0x".into()],
            vec![],
        )
    }
    pub fn fund(&self, opened: &Value, party: usize, amount: u64) -> Result<Value> {
        transaction(
            &[input(opened, 0), input(self.trial.deployment, self.start + party as u64)],
            vec![
                self.channel.clone(),
                output(amount * SHANNONS, &self.funds),
                output((401 - amount) * SHANNONS, &self.trial.owners[party]),
            ],
            vec![hex0x(&self.ledger.data(true, 0)), "0x".into(), "0x".into()],
            self.deps(&[self.channel_index, self.type_index])?,
            vec![channel_witness(abi::fund()), "0x".into()],
            vec![],
        )
    }
    pub fn alone(&self, opened: &Value) -> Result<Value> {
        transaction(
            &[input(opened, 1)],
            vec![output(199 * SHANNONS, &self.trial.owners[0])],
            vec!["0x".into()],
            vec![dep(committed_transaction_hash(self.trial.deployment)?, self.funds_index as u64)],
            vec!["0x".into()],
            vec![],
        )
    }
    pub fn close(&self, opened: &Value, funded: &Value, sigs: &[Vec<u8>; 2], bob: u64) -> Result<Value> {
        transaction(
            &[input(funded, 0), input(opened, 2), input(opened, 1), input(funded, 1)],
            vec![output((1700 - bob) * SHANNONS, &self.trial.owners[0]), output(bob * SHANNONS, &self.trial.owners[1])],
            vec!["0x".into(); 2],
            self.deps(&[self.channel_index, self.type_index, self.funds_index])?,
            vec![channel_witness(self.ledger.close(sigs)), "0x".into(), "0x".into(), "0x".into()],
            vec![],
        )
    }
}
