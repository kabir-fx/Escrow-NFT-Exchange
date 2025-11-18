//! # Refund Offer Handler
//!
//! This module implements the logic for refunding unaccepted escrow offers.
//! Makers can retrieve the ownership of their escrowed NFTs if no taker
//! has accepted their offer.

use crate::{error::ErrorCode, handlers::close_escrow_account, state::Offer};
use anchor_lang::prelude::*;
use mpl_core::{instructions::TransferV1CpiBuilder, ID as MPL_CORE_ID};

/// Accounts required for refunding an escrow offer.
///
/// This struct defines the accounts needed to refund an unaccepted offer.
/// Only the original maker can initiate a refund.
#[derive(Accounts)]
pub struct RefundOffer<'info> {
    /// The Solana System Program (required for PDA creation and transfers).
    ///
    /// A Program type that wraps aroung System Program.
    pub system_program: Program<'info, System>,

    /// The maker who created the offer (must be the signer)
    #[account(mut)]
    pub maker: Signer<'info>,

    /// The NFT being offered for trade
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub asset: UncheckedAccount<'info>,

    /// Optional collection that this asset belongs to
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub collection: Option<UncheckedAccount<'info>>,

    /// PDA that currently owns the offered asset
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(
        mut,
        seeds = [b"escrow", offer_metadata.id.to_le_bytes().as_ref()],
        bump,
    )]
    pub escrow_account: UncheckedAccount<'info>,

    /// The Data account (PDA) that stores all the details of the offer
    #[account(
        mut,
        close = maker,
        has_one = maker,
        seeds = [b"offer", offer_metadata.id.to_le_bytes().as_ref()],
        bump,
    )]
    pub offer_metadata: Account<'info, Offer>,

    /// Metaplex Core Program
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(address = MPL_CORE_ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
}

/// Refunds an unaccepted escrow offer to the maker.
///
/// This function allows the original maker to retrieve the ownership of
/// the offered NFT from the escrow - if the offer has not been accepted.
/// The vault and offer accounts are closed, returning rent to the maker.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
///
/// # Authorization
///
/// Only the original maker can refund their offer. This is enforced by:
/// - `maker` must be a signer of the transaction
/// - `has_one = maker` ensures the offer's maker field matches the signer
///
/// # Returns
///
/// Returns `Ok(())` on successful offer refund, or an error if the operation fails
///
///  # Errors
///
/// * `FailedRefundTransfer` - If the Escrowed NFT transfer fails
/// * `FailedRefundClosure` - If Escrow account closure fails
pub fn refund_offer(ctx: Context<RefundOffer>) -> Result<()> {
    // Convert optional accounts to the format expected by Metaplex Core
    let collection = match &ctx.accounts.collection {
        Some(collection) => Some(collection.to_account_info()),
        None => None,
    };

    // Signer seeds for PDA signing - should use escrow_account seeds since that's the authority
    let escrow_account_seeds = &[
        b"escrow",
        &ctx.accounts.offer_metadata.id.to_le_bytes()[..],
        &[ctx.bumps.escrow_account], // Use the escrow_account bump
    ];
    let signer_seeds = &[&escrow_account_seeds[..]];

    // Transfer the ownership of the NFT from vault to taker
    TransferV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .collection(collection.as_ref())
        .payer(&ctx.accounts.maker.to_account_info())
        .authority(Some(&ctx.accounts.escrow_account.to_account_info()))
        .new_owner(&ctx.accounts.maker.to_account_info())
        .invoke_signed(signer_seeds)
        .map_err(|_| ErrorCode::FailedRefundTransfer)?;

    // Close the vault and return the rent to the maker
    close_escrow_account(
        &ctx.accounts.escrow_account.to_account_info(),
        &ctx.accounts.maker.to_account_info(),
    )
    .map_err(|_| ErrorCode::FailedEscrowClosure)?;

    Ok(())
}
