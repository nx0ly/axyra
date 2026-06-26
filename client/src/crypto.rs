use x3dh_ke::EphemeralKey;
use x25519_dalek::{EphemeralSecret, PublicKey};
use ml_kem::{Decapsulate, Encapsulate, Kem, ml_kem_1024::{DecapsulationKey, EncapsulationKey}};

struct MlKem {
    pub encapsulation_key: EncapsulationKey,
    pub decapsulation_key: DecapsulationKey,
}
struct Curve {
    pub public_key: PublicKey,
    pub private_key: EphemeralSecret,
}
struct ChaCha;

type CurveKeyPair<'a> = (PublicKey, &'a EphemeralSecret);

pub struct Crypto<T> {
    value: T,
}

impl Crypto<MlKem> {
    pub fn keypair(&mut self) {
        let (decapsulation_key, encapsulation_key) = ml_kem::ml_kem_1024::MlKem1024::generate_keypair();

        (self.value.encapsulation_key, self.value.decapsulation_key) = (encapsulation_key, decapsulation_key);
    }
}

impl Crypto<Curve> {
    pub fn keypair(&mut self) -> CurveKeyPair<'_> {
        let secret = x25519_dalek::EphemeralSecret::random_from_rng(rand_core::OsRng);
        let public = PublicKey::from(&secret);

        (self.value.public_key, self.value.private_key) = (public, secret);

        (self.value.public_key, &self.value.private_key)
    }
}

impl Crypto<ChaCha> {
    
}

