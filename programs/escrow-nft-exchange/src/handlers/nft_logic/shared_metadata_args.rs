//! # State Arguments Module
//!
//! This module defines the data structures used for passing metadata arguments
//! to the program's instruction handlers. These arguments are used when creating
//! both collections and assets, providing essential metadata information.

use anchor_lang::prelude::*;

/// Arguments required for creating metadata on Core NFTs
///
/// This struct contains the minimum metadata required to create both collections
/// and assets in the Metaplex Core ecosystem. The name and URI fields are used
/// to identify and locate off-chain metadata.
///
/// # Fields
///
/// * `name` - Human-readable name for the NFT (collection or asset)
/// * `uri` - URI pointing to off-chain JSON metadata (typically hosted on IPFS or Arweave)
#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct MetadataCreationArgs {
    /// The display name for the NFT
    pub name: String,
    /// URI pointing to the off-chain metadata JSON file
    pub uri: String,
}
