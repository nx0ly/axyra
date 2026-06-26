 use std::{cell::RefCell, rc::Rc};
use futures::{SinkExt, StreamExt};
use gloo_console::{error, log, warn};
use gloo_net::websocket::Message;
use ml_kem::{Decapsulate, Encapsulate, Kem};
use shared::{Handshake, Messages};
use wasm_bindgen::prelude::*;
use x25519_dalek::PublicKey;

mod errors;
mod socket;
mod ui;
mod crypto;

use crate::{socket::Socket, ui::init_ui};

type KeyPair = (
    Option<x25519_dalek::EphemeralSecret>,
    x25519_dalek::PublicKey,
);

fn new_keypair() -> KeyPair {
    let secret = x25519_dalek::EphemeralSecret::random_from_rng(rand_core::OsRng);
    let public = PublicKey::from(&secret);
    (Some(secret), public)
}

#[wasm_bindgen(start)]
async fn main() {
    console_error_panic_hook::set_once();
    init_ui().unwrap();

    let (mut tx, mut rx) = futures::channel::mpsc::channel(32);

    let (decapsulation_key, encapsulation_key) = ml_kem::ml_kem_1024::MlKem1024::generate_keypair();

    let keypair: Rc<RefCell<KeyPair>> = Rc::new(RefCell::new(new_keypair()));
    let keypair_outbound = Rc::clone(&keypair);
    let keypair_inbound = Rc::clone(&keypair);

    let (enc, _ct) = encapsulation_key.encapsulate();

    let socket = match Socket::new("ws://localhost:8080") {
        Ok(s) => {
            let (_, public) = &*keypair.borrow();
            tx.try_send(Messages::Handshake(Handshake {
                x25519_pub: public.to_bytes(),
                kem_ct: enc.into(),
            }))
            .unwrap();
            s
        }
        Err(e) => {
            log!("Failed to connect: {}", e.to_string());
            return;
        }
    };

    let Socket { writer, mut reader } = socket;
    let writer = Rc::new(RefCell::new(writer));

    wasm_bindgen_futures::spawn_local(async move {
        while let Some(msg) = rx.next().await {
            *keypair_outbound.borrow_mut() = new_keypair();

            warn!(format!("{:?}", msg));
            writer
                .borrow_mut()
                .send(Message::Bytes(bitcode::encode(&msg)))
                .await
                .unwrap();
        }
    });

    wasm_bindgen_futures::spawn_local(async move {
        let mut root_key = [0u8; 32];
        let mut chain_key = Vec::<u8>::new();

        while let Some(msg) = reader.next().await {
            match msg {
                Ok(Message::Bytes(b)) => {
                    let decoded = bitcode::decode::<Messages>(b.as_slice()).unwrap();
                    log!(format!("{:?}", decoded));

                    match decoded {
                        Messages::Handshake(v) => {
                            let secret = keypair_inbound.borrow_mut().0.take();
                            if let Some(s) = secret {
                                let dh = s.diffie_hellman(&PublicKey::from(v.x25519_pub));
                                let kem = decapsulation_key.decapsulate_slice(&v.kem_ct).unwrap();

                                let mut ikm = [0u8; 64];
                                ikm[..32].copy_from_slice(dh.as_bytes());
                                ikm[32..].copy_from_slice(&kem);

                                let hk = hkdf::Hkdf::<sha2::Sha256>::new(
                                    Some(&root_key),
                                    &ikm,
                                );

                                let mut out = [0u8; 64];
                                hk.expand(&[], &mut out).unwrap();

                                root_key.copy_from_slice(&out[..32]);
                                chain_key = out[32..].to_vec();
                            }
                        }

                        Messages::Message(m) => {
                            
                        }
                        
                        _ => {}
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    error!(e.to_string());
                    break;
                }
            }
        }
    });
}