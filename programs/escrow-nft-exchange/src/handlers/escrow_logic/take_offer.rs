//! # Take Offer Handler
//!
//! This module implements the logic for accepting existing escrow offers.
//! When a taker accepts an offer, they provide the requested SOL and
//! receive the ownership of the maker's NFT in exchange.

use crate::{error::ErrorCode, handlers::close_escrow_account, state::Offer};
use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction;
use mpl_core::{instructions::TransferV1CpiBuilder, ID as MPL_CORE_ID};

/// Accounts required for accepting an escrow offer.
///
/// This struct defines all accounts needed to accept an existing offer.
#[derive(Accounts)]
pub struct TakeOffer<'info> {
    /// The Solana System Program (required for PDA creation and transfers).
    ///
    /// A Program type that wraps aroung System Program.
    pub system_program: Program<'info, System>,

    /// The user initiating the trade (maker of the orignal offer)
    #[account(mut)]
    pub maker: SystemAccount<'info>,

    /// The NFT being offered for trade
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub asset: UncheckedAccount<'info>,

    /// Optional collection that this asset belongs to
    /// CHECK: This account is validated by the Metaplex Core program during transfer
    #[account(mut)]
    pub collection: Option<UncheckedAccount<'info>>,

    /// The user accpeting the trade
    #[account(mut)]
    pub taker: Signer<'info>,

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

/// Accepts an existing escrow offer.
///
/// This function executes the token exchange by:
/// 1. Transferring SOL from the taker to maker's account
/// 2. Transfer the ownership of the NFT from vault to taker
/// 3. Closing both the PDAs
///
/// The operation is atomic - all transfers must succeed or the transaction fails.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
///
/// # Returns
///
/// Returns `Ok(())` on successful account closing, or an error if any of the operation fails
/// 
/// # Errors
///
/// * `FailedNftWithdrawal` - If Escrow NFT transfer fails
/// * `FailedEscrowClosure` - If escrow account closure fails
pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
    // Convert optional accounts to the format expected by Metaplex Core
    let collection = match &ctx.accounts.collection {
        Some(collection) => Some(collection.to_account_info()),
        None => None,
    };

    // Transfer SOL from taker to maker
    let transfer_ix = system_instruction::transfer(
        &ctx.accounts.taker.key(),
        &ctx.accounts.maker.key(),
        ctx.accounts.offer_metadata.requested_sol_amount,
    );

    anchor_lang::solana_program::program::invoke(
        &transfer_ix,
        &[
            ctx.accounts.taker.to_account_info(),
            ctx.accounts.maker.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Signer seeds for PDA signing
    let escrow_account_seeds = &[
        b"escrow",
        &ctx.accounts.offer_metadata.id.to_le_bytes()[..],
        &[ctx.bumps.escrow_account],
    ];
    let signer_seeds = &[&escrow_account_seeds[..]];

    // Transfer the ownership of the NFT from vault to taker
    TransferV1CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .collection(collection.as_ref())
        .payer(&ctx.accounts.taker.to_account_info())
        .authority(Some(&ctx.accounts.escrow_account.to_account_info()))
        .new_owner(&ctx.accounts.taker.to_account_info())
        .invoke_signed(signer_seeds)
        .map_err(|_| ErrorCode::FailedNftWithdrawal)?;

    // Close the vault and return the rent to the maker
    close_escrow_account(
        &ctx.accounts.escrow_account.to_account_info(),
        &ctx.accounts.maker.to_account_info(),
    )
    .map_err(|_| ErrorCode::FailedEscrowClosure)?;

    Ok(())
}
