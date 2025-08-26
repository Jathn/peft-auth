# PEFT Model Authentication PoC

This repository demonstrates a proof-of-concept (PoC) for authentication using
PEFT (Parameter-Efficient Fine-Tuning) models. The core idea is that answers to
certain prompts are only known to the training data of a PEFT model. The model
is trained so that it can generate the background for the answer, which is then
used for authentication.

## Concept

- **PEFT Model as Authenticator**: Instead of storing secrets, the system relies
  on a PEFT model trained on specific data. Only the model can generate the
  correct background/embedding for a given prompt.
- **Authentication Flow**:
  1. The server generates random nonces and a context (e.g., login info).
  2. The client uses the nonces and context to generate embeddings (simulated
     here by deterministic hashing).
  3. Both sides derive a session key from the embeddings and a salt using HKDF.
  4. The client proves knowledge by sending a HMAC tag over the context and
     nonces.
  5. The server verifies the tag.
- **Model Integration**: The current PoC does not yet integrate a real PEFT
  model. Instead, it uses deterministic hashing to simulate adapter/model
  output.

## Implementation

- **auth-core**: Contains core cryptographic functions:
  - `mock_adapter_output`: Simulates model output using hashing.
  - `derive_key`: Derives a session key from embeddings and salt.
  - `generate_hmac`: Generates a HMAC tag for proof of knowledge.
- **server**: Listens for client connections, sends nonces/context, and verifies
  authentication tags.
- **client**: Connects to the server, receives nonces/context, computes
  embeddings and tags, and sends proof.

## Usage

1. Start the server:
   ```bash
   cargo run --bin server
   ```
2. Start the client (in another terminal):
   ```bash
   cargo run --bin client
   ```

## Next Steps

- Integrate a real PEFT model for generating embeddings.
- Expand context and challenge types.
- Add more robust error handling and logging.

## License

This project is licensed under the Apache License 2.0. See
[License.md](./License.md) for full license text.
