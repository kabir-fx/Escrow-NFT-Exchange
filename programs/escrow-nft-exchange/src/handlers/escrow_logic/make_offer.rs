//! # Make Offer Handler
//!
//! This module implements the logic for creating new escrow offers.
//! When a user wants to exchange NFTs, they create an offer by
//! transfering the ownership of their NFT to an escrow vault, alongside
//! a Data account to store all the offer details.
//! Both the accounts are PDAs and are controlled by the Program ID for
//! enhanced security.

use crate::{error::ErrorCode, state::Offer};
use anchor_lang::prelude::*;
use mpl_core::{instructions::TransferV1CpiBuilder, ID as MPL_CORE_ID};

/// Accounts required for creating an escrow offer.
///
/// This struct defines all the accounts needed to create a new offer.
#[derive(Accounts)]
#[instruction(id: u64)]
pub struct MakeOffer<'info> {
    /// The user initiating the trade
    #[account(mut)]
    pub maker: Signer<'info>,

    /// Optional collection that this asset belongs to
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub collection: Option<UncheckedAccount<'info>>,

    /// The NFT being offered for trade
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub asset: UncheckedAccount<'info>,

    /// The escrow account (PDA) that will own the asset
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(
        init,
        payer = maker,
        // Minimal space since it just needs to exist as an owner
        space = 0,
        seeds = [b"escrow", id.to_le_bytes().as_ref()],
        bump,
    )]
    pub escrow_account: UncheckedAccount<'info>,

    /// The data account (PDA) which stores offer details
    #[account(
        init,
        payer = maker,
        space = Offer::INIT_SPACE + Offer::DISCRIMINATOR.len(),
        seeds = [b"offer", id.to_le_bytes().as_ref()],
        bump,
    )]
    pub offer_metadata: Account<'info, Offer>,

    /// Metaplex Core Program
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(address = MPL_CORE_ID)]
    pub mpl_core_program: UncheckedAccount<'info>,

    /// System program for PDA creation
    pub system_program: Program<'info, System>,
}

/// Creates a new escrow offer.
///
/// This function validates the offer parameters, transfers the NFT's ownership from the maker
/// to the escrow account, and initializes the offer_metadata account with the offer details.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
/// * `id` - Unique identifier for this offer
/// * `requested_sol_amount` - Amount of SOL maker is requesting for this exchange (must be > 0)
///
/// # Returns
///
/// Returns `Ok(())` on successful offer creation, or an error if the operation fails
/// 
/// # Errors
///
/// * `InvalidAmount` - If SOL amount is zero
/// * `InvalidAsset` - If an invalid NFT is provided
/// * `NftTransferFailed` - If maker lacks tokens for the transfer
pub fn make_offer(ctx: Context<MakeOffer>, id: u64, requested_sol_amount: u64) -> Result<()> {
    // Validate amounts to ensure that both (wanted, required) tokens are more than 0
    require!(requested_sol_amount > 0, ErrorCode::InvalidAmount);

    require!(
        ctx.accounts.asset.owner == &mpl_core::ID,
        ErrorCode::InvalidAsset
    );

    // Convert optional accounts to the format expected by Metaplex Core
    let collection = match &ctx.accounts.collection {
        Some(collection) => Some(collection.to_account_info()),
        None => None,
    };

    // Transfer ownership of the Metaplex Core asset to the escrow account
    TransferV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .collection(collection.as_ref())
        .payer(&ctx.accounts.maker.to_account_info())
        .authority(Some(&ctx.accounts.maker.to_account_info()))
        .new_owner(&ctx.accounts.escrow_account.to_account_info())
        .invoke()
        .map_err(|_| ErrorCode::NftTransferFailed)?;

    // Save the details of the offer to the offer account
    ctx.accounts.offer_metadata.set_inner(Offer {
        id,
        maker: ctx.accounts.maker.key(),
        asset_address: ctx.accounts.asset.key(),
        requested_sol_amount,
        bump: ctx.bumps.offer_metadata,
    });

    Ok(())
}
