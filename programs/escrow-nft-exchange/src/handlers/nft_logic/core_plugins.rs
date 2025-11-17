//! # Core Asset Plugins Module
//!
//! This module defines the plugin configuration for individual Core Assets.
//! Plugins extend the functionality of assets by adding features like royalties,
//! creator verification, and freeze controls.
//!
//! Core Assets in Metaplex support various plugins that can be attached during
//! creation to provide additional capabilities and restrictions.

use anchor_lang::prelude::*;
use mpl_core::types::RuleSet;
use mpl_core::types::{
    Creator, FreezeDelegate, Plugin, PluginAuthority, PluginAuthorityPair, VerifiedCreators,
    VerifiedCreatorsSignature,
};

/// Returns the complete set of plugins to be attached to a new Core Asset
///
/// This function configures all the plugins that will be active on newly created
/// Core Assets. Each plugin provides specific functionality and is controlled by
/// designated authorities.
///
/// # Plugin Configuration
///
/// - **FreezeDelegate**: Allows programmatic freezing/unfreezing of the asset
/// - **VerifiedCreators**: Ensures only verified creators can modify the asset
/// - **Royalties**: Enforces royalty payments on secondary sales
///
/// # Arguments
///
/// * `creator_address` - The public key of the asset creator (typically the payer
///   or update authority who signed the creation transaction)
///
/// # Returns
///
/// Returns a vector of `PluginAuthorityPair` instances, each containing a plugin
/// and its associated authority configuration.
pub fn get_core_plugins(creator_address: Pubkey) -> Vec<PluginAuthorityPair> {
    let mut plugins: Vec<PluginAuthorityPair> = vec![];

    // The Metaplex Core program can freeze/unfreeze this asset programmatically
    plugins.push(PluginAuthorityPair {
        plugin: Plugin::FreezeDelegate(FreezeDelegate { frozen: false }),
        authority: Some(PluginAuthority::Address {
            address: mpl_core::ID,
        }),
    });

    // Creator verification plugin ensures only verified creators are recognized
    // This is important for authenticity and marketplace trust
    let mut vec_of_verified_creators: Vec<VerifiedCreatorsSignature> = vec![];
    vec_of_verified_creators.push(VerifiedCreatorsSignature {
        address: creator_address,
        verified: true,
    });

    plugins.push(PluginAuthorityPair {
        plugin: Plugin::VerifiedCreators(VerifiedCreators {
            signatures: vec_of_verified_creators,
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });

    // Royalty enforcement plugin for secondary sales
    // Ensures creators receive a percentage of future sales
    let mut vec_of_creators: Vec<Creator> = vec![];
    vec_of_creators.push(Creator {
        address: creator_address,
        percentage: 100,
    });

    let rule_set = RuleSet::None;

    plugins.push(PluginAuthorityPair {
        plugin: Plugin::Royalties(mpl_core::types::Royalties {
            basis_points: 500,
            creators: vec_of_creators,
            rule_set: rule_set,
        }),
        authority: Some(PluginAuthority::UpdateAuthority),
    });

    plugins
}
