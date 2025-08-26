use std::net::TcpListener;
use std::io::{Read, Write};
use rand::Rng;

use auth_core::{mock_adapter_output, derive_key, generate_hmac};

fn main() {
        let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
        println!("Server listening on 127.0.0.1:7878");

        for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                println!("Client connected!");

                let nonce1: [u8; 32] = rand::thread_rng().gen();
                let nonce2: [u8; 32] = rand::thread_rng().gen();
                let salt: [u8; 16] = rand::thread_rng().gen();
                let context = b"login:admin";

                stream.write_all(&nonce1).unwrap();
                stream.write_all(&nonce2).unwrap();
                stream.write_all(&salt).unwrap();
                stream.write_all(&(context.len() as u8).to_be_bytes()).unwrap();
                stream.write_all(context).unwrap();

                let mut tag_buf = [0u8; 32];
                stream.read_exact(&mut tag_buf).unwrap();

                let e1 = mock_adapter_output(&nonce1, "adapter-A");
                let e2 = mock_adapter_output(&nonce2, "adapter-B");
                let key = derive_key(&e1, &e2, &salt);

                let mut full_context = Vec::new();
                full_context.extend_from_slice(context);
                full_context.extend_from_slice(&nonce1);
                full_context.extend_from_slice(&nonce2);

                let expected_tag = generate_hmac(&key, &full_context);

                if tag_buf == expected_tag[..] {
                        println!("✅ Authenticated!");
                        stream.write_all(b"OK").unwrap();
                } else {
                        println!("❌ Authentication failed.");
                        stream.write_all(b"NO").unwrap();
                }
        }
}