//! # Instruction Handlers
//!
//! This module contains all the instruction handlers for the Solana program.
//! Each submodule handles a specific aspect of NFT creation functionality.
//!
//! ## Modules
//!
//! - `core_asset`: Contains the asset initialization logic
//! - `core_plugins`: Contains the plugin configurations for assets
//! - `collection`: Contains the collection initialization logic
//! - `collection_plugins`: Contains the plugin configurations for collections
//!
//! - `shared_metadata_args`: Contains common struct used for metadata args by both collections and assets

pub mod collection;
pub use collection::*;

pub mod core_asset;
pub use core_asset::*;

pub mod shared_metadata_args;
pub use shared_metadata_args::*;

pub mod core_plugins;
pub use core_plugins::*;

pub mod collection_plugins;
pub use collection_plugins::*;
