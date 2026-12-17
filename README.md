# mini-merkle-rs

A simple **Merkle Tree** root calculator built in Rust using SHA-256.

## Features
- Computes SHA-256 hashes for transaction data.
- Builds a Merkle Tree and calculates the Merkle Root.
- Handles odd numbers of leaves by duplicating the last node.
- Includes unit tests to verify data integrity.

## How to Run

Run the application:
```bash
cargo run
```