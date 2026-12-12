use super::*;
use ckb_types::bytes::Bytes;
pub fn packed_tx(tx: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone())?.into())
}

pub fn channel_witness(data: Vec<u8>) -> String {
    hex0x(packed::WitnessArgs::new_builder().input_type(Some(Bytes::from(data)).pack()).build().as_slice())
}

pub fn tx_digest(tx: &Value) -> Result<[u8; 32]> {
    let empty = witness(&[0; 65]);
    let mut preimage = packed_tx(tx)?.calc_tx_hash().as_slice().to_vec();
    preimage.extend((empty.len() as u64).to_le_bytes());
    preimage.extend(empty);
    Ok(ckb_hash(&preimage))
}

pub(super) fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Each signed transaction has one secp input in its group and no extra witnesses.
pub fn sign(tx: &mut Value, index: usize, key: &SecretKey) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(rpc.inputs.len() == rpc.witnesses.len() && index < rpc.inputs.len());
    let message = Message::from_digest(tx_digest(tx)?);
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(id.to_i32() as u8);
    tx["witnesses"][index] = json!(hex0x(&witness(&sig)));
    Ok(())
}
