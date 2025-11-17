//! # Core Asset Creation Handler
//!
//! This module implements the logic for creating individual Core Assets using the Metaplex Core program.
//! Assets represent the actual NFTs that users can own, trade, and interact with. They can optionally
//! belong to collections for organizational purposes.
//!
//! Assets have their own metadata, ownership, and authority structures, providing fine-grained
//! control over individual NFTs within the ecosystem.

use anchor_lang::prelude::*;

use super::{get_core_plugins, MetadataCreationArgs};
use crate::error::ErrorCode;

use mpl_core::{instructions::CreateV2CpiBuilder, ID as MPL_CORE_ID};
/// Accounts required for creating a Core Asset
///
/// This struct defines all the accounts that must be provided when creating a new asset.
/// It includes optional fields for collections and authorities, allowing flexibility in
/// how assets are created and managed.
#[derive(Accounts)]
pub struct CreateAsset<'info> {
    /// The asset account that will be created and initialized
    /// This account will hold the asset's metadata and ownership information
    #[account(mut)]
    pub asset: Signer<'info>,

    /// Optional collection that this asset belongs to
    /// If provided, the asset will be associated with the specified collection
    #[account(mut)]
    pub collection: Option<UncheckedAccount<'info>>,

    /// Optional authority that can manage the asset
    /// This account may have special permissions over the asset's lifecycle
    pub authority: Option<Signer<'info>>,

    /// Account that pays for the transaction fees and rent costs
    /// This account must have sufficient SOL to cover all costs
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Optional initial owner of the asset
    /// If not provided, the payer becomes the default owner
    /// CHECK: this account will be checked by the mpl_core program
    pub owner: Option<UncheckedAccount<'info>>,

    /// Optional update authority that can modify the asset's metadata
    /// If provided, this account will have permission to update asset details
    /// CHECK: this account will be checked by the mpl_core program
    pub update_authority: Option<UncheckedAccount<'info>>,

    /// Solana System Program - required for account creation
    pub system_program: Program<'info, System>,

    /// Metaplex Core Program - the program that will actually create the asset
    /// CHECK: this account is checked by the address constraint
    #[account(address = MPL_CORE_ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
}

/// Creates a new Core Asset using Metaplex Core
///
/// This function creates an individual NFT asset that can optionally be part of a collection.
/// It handles all the necessary account conversions and builds the appropriate Metaplex Core
/// instruction to create the asset with the specified metadata.
///
/// The function provides maximum flexibility by allowing optional parameters for collection
/// association, authorities, and ownership, making it suitable for various NFT creation scenarios.
///
/// # Arguments
///
/// * `ctx` - Context containing all validated accounts for asset creation
/// * `args` - Metadata arguments (name and URI) for the new asset
///
/// # Returns
///
/// Returns `Ok(())` on successful asset creation, or an error if the operation fails
///
/// # Errors
///
/// This function will return `ErrorCode::FailedAssetCreation` if the Metaplex Core
/// program fails to create the asset for any reason.
///
/// # Notes
///
/// - If no collection is provided, the asset will be created as a standalone NFT
/// - If no owner is specified, the payer account typically becomes the owner
/// - All optional authorities can be set to None for default behavior
pub fn create_core_asset(ctx: Context<CreateAsset>, args: MetadataCreationArgs) -> Result<()> {
    // Convert optional accounts to the format expected by Metaplex Core
    let collection = match &ctx.accounts.collection {
        Some(collection) => Some(collection.to_account_info()),
        None => None,
    };

    let authority = match &ctx.accounts.authority {
        Some(authority) => Some(authority.to_account_info()),
        None => None,
    };

    let owner = match &ctx.accounts.owner {
        Some(owner) => Some(owner.to_account_info()),
        None => None,
    };

    let update_authority = match &ctx.accounts.update_authority {
        Some(update_authority) => Some(update_authority.to_account_info()),
        None => None,
    };

    // Determine the creator address: use update_authority if provided, otherwise use payer
    // This ensures the creator is verified since they're signing the transaction
    let creator_address = match &ctx.accounts.update_authority {
        Some(update_authority) => update_authority.key(),
        None => ctx.accounts.payer.key(),
    };

    // Build and invoke the CreateV2 instruction via CPI
    // This creates the actual asset on the Metaplex Core program
    CreateV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .asset(&ctx.accounts.asset.to_account_info())
        .collection(collection.as_ref())
        .plugins(get_core_plugins(creator_address))
        .external_plugin_adapters(vec![])
        .authority(authority.as_ref())
        .payer(&ctx.accounts.payer.to_account_info())
        .owner(owner.as_ref())
        .update_authority(update_authority.as_ref())
        .system_program(&ctx.accounts.system_program)
        // Metadata arguments
        .name(args.name)
        .uri(args.uri)
        .invoke()
        // Convert any errors to our custom error type
        .map_err(|_| error!(ErrorCode::FailedAssetCreation))?;

    Ok(())
}
