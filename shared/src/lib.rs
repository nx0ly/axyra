use bytes::Bytes;
use ml_kem::ml_kem_1024;
use bitcode::{Encode, Decode};

pub type KemCiphertextBytes = [u8; 1568];

#[derive(Debug, Encode, Decode)]
pub enum Messages {
    Handshake(Handshake),
    Message(Message)
}

#[derive(Debug, Encode, Decode)]
pub struct Handshake {
    pub x25519_pub: [u8; 32],
    
    // https://docs.rs/ml-kem/0.3.2/ml_kem/ml_kem_1024/type.Ciphertext.html
    pub kem_ct: KemCiphertextBytes,
}

#[derive(Debug, Encode, Decode)]
pub struct Message {
    // pub ata: Bytes,
    pub nonce: u32,
}
