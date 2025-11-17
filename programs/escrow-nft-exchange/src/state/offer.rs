//! # Offer State
//!
//! This module defines the core data structure for escrow offers.
//! The `Offer` account stores all the necessary information about
//! a NFT exchange offer.

use anchor_lang::prelude::*;

/// Represents an escrow offer for NFT exchange.
///
/// This account is created when a user makes an offer and stores
/// the offer details, including the NFT involved, amounts,
/// and the maker's identity. The account is stored at a PDA
/// derived from `["offer", id]`.
#[account]
#[derive(InitSpace)]
pub struct Offer {
    /// Unique identifier for this offer.
    /// Used in PDA derivation and offer lookup.
    pub id: u64,

    /// The public key of the user who created this offer.
    pub maker: Pubkey,

    /// The public key of the NFT offered by the maker
    pub asset_address: Pubkey,

    /// The amount of SOL that the taker must provide
    pub requested_sol_amount: u64,

    /// The bump seed used in PDA derivation.
    pub bump: u8,
}
