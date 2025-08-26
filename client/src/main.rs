use std::net::TcpStream;
use std::io::{Read, Write};

use auth_core::{mock_adapter_output, derive_key, generate_hmac};

fn main() {
        let mut stream = TcpStream::connect("127.0.0.1:7878").unwrap();
        println!("Connected to server");

        let mut nonce1 = [0u8; 32];
        let mut nonce2 = [0u8; 32];
        let mut salt = [0u8; 16];
        let mut context_len = [0u8; 1];

        stream.read_exact(&mut nonce1).unwrap();
        stream.read_exact(&mut nonce2).unwrap();
        stream.read_exact(&mut salt).unwrap();
        stream.read_exact(&mut context_len).unwrap();

        let mut context = vec![0u8; context_len[0] as usize];
        stream.read_exact(&mut context).unwrap();

        let e1 = mock_adapter_output(&nonce1, "adapter-A");
        let e2 = mock_adapter_output(&nonce2, "adapter-B");
        let key = derive_key(&e1, &e2, &salt);

        let mut full_context = Vec::new();
        full_context.extend_from_slice(&context);
        full_context.extend_from_slice(&nonce1);
        full_context.extend_from_slice(&nonce2);

        let tag = generate_hmac(&key, &full_context);
        stream.write_all(&tag).unwrap();

        let mut buf = [0u8; 2];
        stream.read_exact(&mut buf).unwrap();
        println!("Server says: {}", String::from_utf8_lossy(&buf));
}