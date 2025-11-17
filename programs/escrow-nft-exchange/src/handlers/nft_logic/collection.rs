//! # Collection Creation Handler
//!
//! This module implements the logic for creating Core Collections using the Metaplex Core program.
//! Collections serve as organizational containers for NFTs, allowing creators to group related
//! assets together and manage them collectively.
//!
//! Collections can have their own metadata and update authorities, providing flexibility
//! in how they're managed and updated over time.

use anchor_lang::prelude::*;
use mpl_core::{instructions::CreateCollectionV2CpiBuilder, ID as MPL_CORE_ID};

use super::{get_collection_plugins, MetadataCreationArgs};
use crate::error::ErrorCode;

/// Accounts required for creating a Core Collection
///
/// This struct defines all the accounts that must be provided when creating a new collection.
/// It includes validation constraints and account type specifications to ensure proper
/// interaction with the Metaplex Core program.
#[derive(Accounts)]
pub struct CreateCollection<'info> {
    /// The collection account that will be created and initialized
    /// This account will hold the collection's metadata and state
    #[account(mut)]
    pub collection: Signer<'info>,

    /// Optional update authority that can modify the collection's metadata
    /// If provided, this account will have permission to update collection details
    /// CHECK: this account will be checked by the mpl_core program
    pub update_authority: Option<UncheckedAccount<'info>>,

    /// Account that pays for the transaction fees and rent costs
    /// This account must have sufficient SOL to cover all costs
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Solana System Program - required for account creation
    pub system_program: Program<'info, System>,

    /// Metaplex Core Program - the program that will actually create the collection
    /// CHECK: this account is checked by the address constraint
    #[account(address = MPL_CORE_ID)]
    pub mpl_core_program: UncheckedAccount<'info>,
}

/// Creates a new Core Collection using Metaplex Core
///
/// This function serves as the main entry point for collection creation. It takes the validated
/// accounts from the context and metadata arguments, then constructs and invokes the appropriate
/// Metaplex Core instruction to create the collection.
///
/// The function handles the conversion of Anchor account types to the raw account infos required
/// by the Metaplex Core CPI builder, and includes proper error handling for failed operations.
///
/// # Arguments
///
/// * `ctx` - Context containing all validated accounts for collection creation
/// * `args` - Metadata arguments (name and URI) for the new collection
///
/// # Returns
///
/// Returns `Ok(())` on successful collection creation, or an error if the operation fails
///
/// # Errors
///
/// This function will return `ErrorCode::FailedCollectionCreation` if the Metaplex Core
/// program fails to create the collection for any reason.
pub fn create_core_collection(
    ctx: Context<CreateCollection>,
    args: MetadataCreationArgs,
) -> Result<()> {
    // Convert optional update_authority to the format expected by Metaplex Core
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

    // Build and invoke the CreateCollectionV2 instruction via CPI
    // This creates the actual collection on the Metaplex Core program
    CreateCollectionV2CpiBuilder::new(&ctx.accounts.mpl_core_program.to_account_info())
        .collection(&ctx.accounts.collection.to_account_info())
        .payer(&ctx.accounts.payer.to_account_info())
        .plugins(get_collection_plugins(creator_address))
        .external_plugin_adapters(vec![])
        .update_authority(update_authority.as_ref())
        .system_program(&ctx.accounts.system_program)
        // Metadata arguments
        .name(args.name)
        .uri(args.uri)
        .invoke()
        // Convert any errors to our custom error type
        .map_err(|_| error!(ErrorCode::FailedCollectionCreation))?;

    Ok(())
}
