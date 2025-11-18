## Escrow NFT Exchange (Solana + Anchor + Metaplex Core)

**Escrow NFT Exchange** is an on-chain Solana program (Anchor) that enables **trustless NFT-for-SOL trades** using an escrow vault, built on top of **Metaplex Core**.

## Overview

This project implements a trustless escrow mechanism that allows users to trade NFTs for SOL (Solana's native token). The system ensures atomic transactions where either the trade completes successfully or the original state is preserved, preventing any loss of assets.

## Features

### Core Functionality
- **Create NFT Collections**: Initialize new Metaplex Core collections with metadata
- **Create NFT Assets**: Mint individual NFTs within collections
- **Make Offers**: Lock an NFT in escrow and specify the desired SOL amount
- **Take Offers**: Accept existing offers by paying the requested SOL amount
- **Refund Offers**: Cancel unaccepted offers and reclaim NFT ownership

### Security Features
- **Program Derived Addresses (PDAs)**: Secure account management controlled by the program
- **Atomic Transactions**: All-or-nothing execution preventing partial state changes
- **Escrow Protection**: NFTs are locked in program-controlled accounts during offers
- **Access Control**: Strict validation of ownership and permissions

## Architectural Diagram

![ARCH](./assets/arch.svg)

## User Stories

### Project Name - **Decentralized Escrow NFT Transfer**

### **Value Proposition:**

Our decentralized Escrow NFT protocol on Solana enables **trustless NFT ↔ SOL trades.** Creators can list their NFTs for sale without giving custody to centralized marketplaces, and buyers can purchase NFTs knowing the trade will either **complete atomically** or **fully fail**, with no risk of being rugged.

### **Product-Market Fit:**

The current NFT trading is very manual and induces a lot of labour. Users are first required to send SOL to the creator and then expect the NFT to be exchanged or vice versa. Trading this way is quite risky as the entire transaction is dependent on user trust with no assurance or security.

Our protocol addresses these concerns by providing an **on-chain escrow layer** where:

- NFTs are held by a **program-owned escrow account (PDA)**.
- SOL and NFTs move atomically in a single transaction.
- Makers can cancel unaccepted offers and retrieve their NFTs safely.

### **Target User Profiles:**

- **The “Independent NFT Creator” (Maker)**
    - Wants to list NFTs they own in a secure trustless way.
    - Retain control over their assets
    - Avoid relying on centralized escrow bots or manual trades.
- **The “NFT Collector / Trader” (Taker)**
    
    Wants to buy NFTs directly from creators or peers, with guarantees that either the NFT and SOL both move or nothing does (atomicity).
    
- **The “Marketplace / Wallet Integrator” (Developer)**
    
    Wants a simple on-chain escrow primitive they can integrate into their own UI, marketplace, or wallet to support safe NFT↔SOL swaps.

### **User Story ID:** ADV-001

#### **1. User Persona**

**Name:** Alice

**Role:** NFT creator (Maker)

**Goal:** Mint NFTs and list them for sale in a way that is trustless, transparent, and reversible if they change their mind.

#### **2. User Story:** As a NFT creator, I want to **create an NFT and make an on-chain offer** specifying the SOL price so that buyers can safely purchase my NFT without having to trust me or a third party.

#### **3. Acceptance Criteria**

**Functionality:**

- The creator can create a **collection** on Metaplex Core.
- The creator can mint **core assets (NFTs)** in that collection.
- The creator can call **`make_offer` instruction** to:
    - Lock their NFT in an **escrow PDA** owned by the program.
    - Create an `Offer` account that stores the details of the offer: `id`, `maker`, `asset_address`, and `requested_sol_amount`.
- If the `requested_sol_amount` is `0`, the transaction fails with `InvalidAmount`.
- If the NFT is not a valid Metaplex Core asset or not owned by the maker, the offer creation fails with `InvalidAsset`.
- The platform supports the user to refund their offer to retake the ownership of NFTs back to their creator’s account.

**Security:**

- The NFT is owned by a **program-derived escrow account**, not by any human.
- Only the program can move the NFT out of escrow, following the rules of `take_offer` or `refund_offer` instructions.
- The maker cannot change the `requested_sol_amount` after offer creation; they must refund and re-list.

#### **4. Priority:** High

### **User Story ID:** ADV-002

#### **1. User Persona**

**Name:** Bob

**Role:** NFT Collector (Taker)

**Goal:** Safely buy NFTs listed by others, with a guarantee that they either receive the NFT or keep their SOL.

#### **2. User Story:** As an NFT collector, I want to **accept an existing on-chain offer** by paying the requested SOL amount so that I can own the NFT in a single atomic transaction without trusting the seller.

#### **3. Acceptance Criteria**

**Functionality:**

- The taker can discover an existing `Offer` with:
    - `asset_address`
    - `requested_sol_amount`
    - `maker`
- The creator can call **`take_offer` instruction** to perform the following operations in a single atomic transaction:
    - Transfer the requested SOL to `maker`.
    - Transfer the NFT ownership from `escrow_account` to `taker`.
- On successful transfer the Escrow and offer accounts are closed and rent is reclaimed by the `maker`.

**Security:**

- If the taker doesn’t have enough SOL, the transaction fails with `FailedNftTransfer`.
- If the offer has already been taken or refunded, `take_offer` fails because the involved accounts no longer match expectations or exist.

#### **4. Priority:** High

### **User Story ID:** ADV-003

#### **1. User Persona**

- **Name:** Sarah
- **Role:** NFT Creator (Maker)
- **Goal:** Cancel an offer that hasn’t been accepted yet and reclaim her NFT.

#### **2. User Story**

As a maker, I want to **refund my unaccepted offer** so that I can retrieve the ownership of my NFT back from escrow.

#### **3. Acceptance Criteria**

**Functionality:**

- The maker calls **`refund_offer`** instruction to transfer the NFT ownership from the `escrow_account` back to the `maker`.
- The escrow account and offer metadata account are closed and rent is returned back to the maker.

**Security:**

- Only the original maker can refund their own offer.
- If the NFT transfer back to the maker fails, the operation fails with `FailedRefundTransfer`.
- If account closures fail, the operation fails with `FailedEscrowClosure`.
#### **4. Priority:** Medium–High

## Verifiable addresses (Devnet)
Make Offer Signature: [3V9xEpAVs9DdFezUQsGQ2X5ivV5MKmQZUWLaRdTaAHq46Abmvj2AHv35iUjJNM5gpYRi816j7YHwUANxkSPCx67k](https://explorer.solana.com/tx/3V9xEpAVs9DdFezUQsGQ2X5ivV5MKmQZUWLaRdTaAHq46Abmvj2AHv35iUjJNM5gpYRi816j7YHwUANxkSPCx67k?cluster=devnet)

Take Offer Signature: [PCSFfS9R8rqFt6BGhXbVgTz4uy4mSWXHFMoRj1fXXYMFbUQmTuWR31TEHzx5s7ERAwAFpyvD6xwybMg4wzMZeE7](https://explorer.solana.com/tx/PCSFfS9R8rqFt6BGhXbVgTz4uy4mSWXHFMoRj1fXXYMFbUQmTuWR31TEHzx5s7ERAwAFpyvD6xwybMg4wzMZeE7?cluster=devnet)

Refund Offer Signature: [3QYQr9g8dbBTay2r8rxFz43JUppxXFQzvp8W2TJuYxCq5ch3TBvz4ruGTRLV6YcCKyBuDZox1ZeJKqkG5PwKQdY1](https://explorer.solana.com/tx/3QYQr9g8dbBTay2r8rxFz43JUppxXFQzvp8W2TJuYxCq5ch3TBvz4ruGTRLV6YcCKyBuDZox1ZeJKqkG5PwKQdY1?cluster=devnet)


## Prerequisites

- **Rust**: Latest stable version (via rustup)
- **Solana CLI**: `v1.18.4` or later
- **Anchor**: `v0.32.1`
- **Node.js**: `v18+` and Yarn
- **Solana configuration**
  - A funded devnet wallet at `~/.config/solana/id.json` (or set `ANCHOR_WALLET`)
  - `Anchor.toml` provider:
    - `cluster = "devnet"`
    - `wallet = "~/.config/solana/id.json"`

## Setup & Usage

### 1. Clone the repository
```bash
git clone https://github.com/kabir-fx/Escrow-NFT-Exchange.git
cd Escrow-NFT-Exchange
```

### 2. Install dependencies

```bash
yarn install
```

### 3. Build the program and create Codama client

Build the Anchor program and create TS components from your anchor smart contract.

```bash
yarn run regenerate-client
```

### 4. Run tests

Test the smart contract functionality.

```bash
yarn test
```

![TESTS](./assets/tests.png)

## Project Structure

```bash
├── programs/escrow-nft-exchange/                   # Rust smart contract (Anchor program)
│   ├── src/
│   │   ├── lib.rs                                  # Program entrypoint & instruction definitions
│   │   ├── error.rs                                # Custom error definitions
│   │   ├── handlers/                               # Instruction handlers
│   │   │   ├── escrow_logic/                       # Escrow offer lifecycle (make/take/refund)
│   │   │   │   ├── make_offer.rs                   # Make offer handler
│   │   │   │   ├── take_offer.rs                   # Take offer handler
│   │   │   │   ├── refund_offer.rs                 # Refund offer handler
│   │   │   │   └── shared_utils.rs                 # Shared escrow utilities
│   │   │   └── nft_logic/                          # Metaplex Core NFT & collection logic
│   │   │       ├── collection.rs                   # Collection creation logic
│   │   │       ├── collection_plugins.rs           # Collection plugin helpers
│   │   │       ├── core_asset.rs                   # Core asset (NFT) creation logic
│   │   │       ├── core_plugins.rs                 # Core asset plugin helpers
│   │   │       └── shared_metadata_args.rs         # Shared metadata argument types
│   │   └── state/                                  # On-chain state definitions
│   │       ├── mod.rs                              # State module exports
│   │       └── offer.rs                            # Offer account definition
│   └── Cargo.toml                                  # Rust/Anchor program configuration
├── tests/                                          # Vitest + Gill integration tests
├── assets/                                         # Placeholder for sample images/assets
├── create-codama-client.ts                         # Script to generate TS client from IDL
├── confetti.ts                                     # Fun script run after tests pass
├── Anchor.toml                                     # Anchor workspace configuration
└── Cargo.toml                                      # Workspace-level Rust configuration
```

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and ensure tests pass: `yarn test`
4. Submit a pull request

## Acknowledgments

- Built with [Anchor Framework](https://www.anchor-lang.com/)
- Powered by [Metaplex Core](https://www.metaplex.com/)
- Client generation with [Codama](https://www.codama.idl/)