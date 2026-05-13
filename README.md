# Rusty-Ledger

> *A minimalist blockchain kernel — forge blocks, mine proof-of-work, and master Rust.*

---

## Overview

**Rusty-Ledger** is an educational blockchain module built from scratch in Rust. It implements the three pillars of a decentralized ledger — **transactions**, **Proof-of-Work mining**, and **cryptographic chain validation** — while leaning heavily on Rust's ownership model for memory safety. The project is intentionally minimal: no networking, no consensus protocol, no virtual machine. Just the kernel, cleanly factored so you can study how a blockchain *actually* works under the hood.

---

## Key Features

| Feature | Description |
|---|---|
| **Transactions** | Create value transfers between accounts (`sender → receiver, amount`) |
| **PoW Mining** | SHA-256 based nonce search — hash must start with `0000` (difficulty = 4) |
| **Chain Validation** | Three-point integrity check: hash correctness, chain linkage, and PoW proof |
| **JSON Persistence** | Full chain state saved to and loaded from `chain.json` via Serde |
| **Modular Architecture** | Clean separation of concerns across `blockchain`, `crypto`, `storage`, and `utils` |
| **Typed CLI** | Subcommand interface powered by Clap's derive macros |

---

## Tech Stack

| Layer | Technology |
|---|---|
| Language | Rust (Edition 2021) |
| Hashing | `sha2` crate (SHA-256) |
| Serialization | `serde` + `serde_json` |
| CLI | `clap` 4.x (derive mode) |

---

## Project Structure

```
oxide-chain/
├── Cargo.toml
└── src/
    ├── main.rs                     # CLI entry point (add, mine, print, validate)
    ├── blockchain/
    │   ├── mod.rs                  # Blockchain — manages chain & pending txs
    │   ├── block.rs                # Block — structure + calculate_hash() + mine()
    │   └── transaction.rs          # Transaction — sender, receiver, amount
    ├── crypto/
    │   └── mod.rs                  # sha256() wrapper
    ├── storage/
    │   └── mod.rs                  # save_to_file() / load_from_file()
    └── utils/
        └── mod.rs                  # DIFFICULTY constant, current_timestamp()
```

### Module responsibilities

- **`blockchain`** — Core domain types. `Blockchain` owns the chain `Vec<Block>` and pending `Vec<Transaction>`. `Block::mine()` runs the PoW loop; `Blockchain::is_valid()` audits the entire chain.
- **`crypto`** — Thin wrapper around `sha2::Sha256`. Produces hex-encoded digests.
- **`storage`** — Serializes the full `Blockchain` struct to pretty-printed JSON. Automatically called after `add` and `mine`.
- **`utils`** — Shared constants (`DIFFICULTY = 4`) and helpers (`current_timestamp()`).

---

## Installation & Usage

### Prerequisites

- Rust toolchain (install via [rustup](https://rustup.rs))

### Build

```bash
git clone <your-repo-url>
cd oxide-chain
cargo build --release
```

### CLI Commands

```bash
# Add a transaction to the pending pool
cargo run -- add Alice Bob 100

# Mine all pending transactions into a new block
cargo run -- mine

# Print the entire blockchain
cargo run -- print

# Validate chain integrity
cargo run -- validate
```

State is persisted to `chain.json` in the working directory after every `add` and `mine`. Delete this file to start a fresh chain.

### Example Session

```
$ cargo run -- add Alice Bob 100
[INIT] No chain.json found — creating new blockchain with Genesis Block.
[OK] Transaction added to pending pool.

$ cargo run -- mine
[MINE] Mining 1 transaction...
[OK] Block #1 mined! (nonce = 35240, hash = 0000adff...)

$ cargo run -- print
========== BLOCKCHAIN ==========
Block #0  (Genesis)  —  hash: 00007957...
Block #1              —  hash: 0000adff...
  → Alice sent 100 to Bob

$ cargo run -- validate
[VALID] Blockchain is intact — all blocks pass verification.
```

---

## Core Concepts Explained

### Proof of Work (`Block::mine()`)

The miner iterates `nonce` from 0 upward, computing:

```
hash = SHA256(index + timestamp + tx_data + previous_hash + nonce + difficulty)
```

It stops when `hash.starts_with("0000")`. There is no shortcut — the only way to find a valid hash is brute force. This asymmetry (hard to find, trivial to verify) is the security foundation of PoW blockchains. On this machine, difficulty 4 takes tens of thousands of attempts (~milliseconds). Bump it to 5 and you'll feel the exponential wall.

### Chain Validation (`Blockchain::is_valid()`)

Three checks per block (starting from index 1):

1. **Data integrity** — recompute `calculate_hash()` and compare. If they differ, the block was tampered with.
2. **Chain linkage** — `block.previous_hash` must equal the *actual* hash of the preceding block. A broken link means the chain was spliced.
3. **PoW proof** — the stored hash must still satisfy the difficulty target. A block that was never mined (or mined at a lower difficulty) is rejected.

Genesis block (index 0) is implicitly trusted as the anchor.

---

## Reflections

**On Rust and blockchains.** The ownership system is a natural fit for chain data structures. A `Blockchain` *owns* its blocks and transactions — there's no garbage collector, no reference counting overhead, yet you never worry about double-frees or dangling pointers. The compiler catches mistakes at compile time that in other languages would become consensus-breaking bugs at runtime.

**Key Rust patterns used:**

- `std::mem::take()` in `mine_pending()` — drains the pending pool without cloning, transferring ownership in one atomic move
- Immutable borrow (`&self`) for `calculate_hash()` — the miner can call it millions of times without copying the block
- Mutable borrow (`&mut self`) for `mine()` — only the nonce and hash fields are mutated; the compiler guarantees no other code can read an inconsistent state mid-mine

**What this project deliberately omits (and why):** networking, a mempool, signature verification, UTXO/account models, a VM layer, dynamic difficulty adjustment, and Merkle trees. Each of these is a natural next step — and each is easier to add when the core is clean and well-understood.
