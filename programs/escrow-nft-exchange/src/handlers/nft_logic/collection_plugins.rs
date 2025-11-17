//! # Collection Plugins Module
//!
//! This module defines the plugin configuration for Core Collections.
//! Collection plugins provide governance and verification features that apply
//! to all assets within the collection.
//!
//! Collections in Metaplex Core can have plugins that affect the entire collection,
//! providing unified control over creator verification and royalty structures.

use anchor_lang::prelude::*;
use mpl_core::types::{
    Creator, Plugin, PluginAuthority, PluginAuthorityPair, RuleSet, VerifiedCreators,
    VerifiedCreatorsSignature,
};

/// Returns the complete set of plugins to be attached to a new Core Collection
///
/// This function configures plugins that will govern the entire collection and
/// affect all assets created within it. Collection-level plugins provide
/// standardized rules and verification across the collection.
///
/// # Plugin Configuration
///
/// - **VerifiedCreators**: Ensures collection-wide creator verification
/// - **Royalties**: Sets default royalty structure for the entire collection
///
/// # Arguments
///
/// * `creator_address` - The public key of the collection creator (typically the payer
///   or update authority who signed the creation transaction)
///
/// # Returns
///
/// Returns a vector of `PluginAuthorityPair` instances for collection-level plugins.
pub fn get_collection_plugins(creator_address: Pubkey) -> Vec<PluginAuthorityPair> {
    let mut plugins: Vec<PluginAuthorityPair> = vec![];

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
