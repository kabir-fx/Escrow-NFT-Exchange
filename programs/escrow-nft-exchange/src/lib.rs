#![allow(unexpected_cfgs)]

pub mod error;
pub mod handlers;
use handlers::*;
pub mod state;

use anchor_lang::prelude::*;

declare_id!("BBqERt2ek56J2huz6QdE8qBhpuqLVEnsw1GMeWd6U4iv");

#[program]
pub mod escrow_nft_exchange {
    use super::*;

    /// Creates a new Core Asset within a collection
    ///
    /// This instruction creates an individual NFT asset that can optionally belong to a collection.
    /// Assets represent the actual NFTs that users can own, trade, and interact with.
    /// Each asset has its own metadata and can be associated with a collection for organization.
    ///
    /// # Arguments
    ///
    /// * `ctx` - Context containing all required accounts for asset creation
    /// * `args` - Metadata arguments containing name and URI for the asset
    ///
    /// # Accounts Required
    ///
    /// * `asset` - The asset account to be created (must be a signer)
    /// * `collection` - Optional collection this asset belongs to
    /// * `authority` - Optional authority that can manage the asset
    /// * `payer` - Account paying for the transaction fees and rent
    /// * `owner` - Optional initial owner of the asset
    /// * `update_authority` - Optional account that can update the asset metadata
    /// * `system_program` - Solana System Program
    /// * `mpl_core_program` - Metaplex Core Program
    ///
    /// # Errors
    ///
    /// Returns `FailedAssetCreation` if the Metaplex Core program fails to create the asset
    pub fn create_core_asset(ctx: Context<CreateAsset>, args: MetadataCreationArgs) -> Result<()> {
        handlers::create_core_asset(ctx, args)
    }

    /// Creates a new Core Collection on the Metaplex Core program
    ///
    /// This instruction initializes a new NFT collection that can contain multiple assets.
    /// Collections serve as containers for organizing related NFTs and can have their own
    /// metadata including name and URI pointing to off-chain data.
    ///
    /// # Arguments
    ///
    /// * `ctx` - Context containing all required accounts for collection creation
    /// * `args` - Metadata arguments containing name and URI for the collection
    ///
    /// # Accounts Required
    ///
    /// * `collection` - The collection account to be created (must be a signer)
    /// * `update_authority` - Optional account that can update the collection metadata
    /// * `payer` - Account paying for the transaction fees and rent
    /// * `system_program` - Solana System Program
    /// * `mpl_core_program` - Metaplex Core Program
    ///
    /// # Errors
    ///
    /// Returns `FailedCollectionCreation` if the Metaplex Core program fails to create the collection
    pub fn create_core_collection(
        ctx: Context<CreateCollection>,
        args: MetadataCreationArgs,
    ) -> Result<()> {
        handlers::create_core_collection(ctx, args)
    }

    /// Creates a new escrow offer.
    ///
    /// This instruction allows a user (maker) to create an offer to exchange NFTs
    /// for SOL. The requested amount (lamports) for the SOL are configured by the
    /// maker itself. The Escrow account is assigned as the owner of the NFT until
    /// the offer is taken or refunded.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    /// * `id` - A unique identifier for this offer (used in PDA derivation)
    /// * `token_b_wanted_amount` - Amount of SOL the maker wants in exchange (must be > 0)
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The user creating the offer [Signer]
    /// * `escrow_account` - Unchecked account (PDA) that will own the asset (NFT)
    /// * `asset` - Unchecked account, the NFT that is being offered for trade
    /// * `collection` - Optional Unchecked account: Metaplex Core Collection
    /// * `offer_metadata` - Data account (PDA) that will store all the offer details
    /// * System programs and token programs
    ///
    /// # Errors
    ///
    /// * `InvalidAmount` - If either amount is zero
    /// * `InvalidAsset` - If maker tries to trade a NFT, it does not own
    /// * `FailedNftWithdrawal` - If NFT transfer fails
    pub fn make_offer(ctx: Context<MakeOffer>, id: u64, requested_sol_amount: u64) -> Result<()> {
        handlers::make_offer(ctx, id, requested_sol_amount)
    }

    /// Accepts an existing escrow offer.
    ///
    /// This instruction allows a user (taker) to accept an offer by providing
    /// the requested SOL amount. The exchange is executed atomically: taker
    /// becomes the new owner of the NFT, maker receives SOL from taker.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The original offer creator (not a signer in this instruction)
    /// * `asset` - Unchecked account, the NFT that is being offered for trade
    /// * `collection` - Optional Unchecked account: Metaplex Core Collection
    /// * `taker` - The user accepting the offer [Signer]
    /// * `escrow_account` - Unchecked account (PDA) that currently owns the asset (NFT)
    /// * `offer_metadata` - Data account (PDA) storing all the offer details
    ///
    /// # Errors
    ///
    /// * `NftTransferFailed` - If taker doesn't have enough SOL
    /// * `FailedVaultClosure` - Failed to close vault account
    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        handlers::take_offer(ctx)
    }

    /// Refunds an unaccepted escrow offer.
    ///
    /// This instruction allows the to retrieve the ownership of the NFT from the
    /// escrow - if the offer has not been accepted. The escrow and the offer
    /// metadata accounts are closed, returning rent to the maker.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The offer creator [Signer]
    /// * `asset` - Unchecked account, the NFT that is being offered for trade
    /// * `collection` - Optional Unchecked account: Metaplex Core Collection
    /// * `escrow_account` - Unchecked account (PDA) that currently owns the asset (NFT)
    /// * `offer_metadata` - Data account (PDA) storing all the offer details
    ///
    /// # Errors
    ///
    /// * `FailedRefundTransfer` - If Escrow NFT transfer fails
    /// * `FailedEscrowClosure` - If escrow account closure fails
    pub fn refund_offer(ctx: Context<RefundOffer>) -> Result<()> {
        handlers::refund_offer(ctx)
    }
}
