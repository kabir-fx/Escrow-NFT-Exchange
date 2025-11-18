//! # Error Codes
//!
//! This module defines all custom error codes used by the escrow program.
//! Each error provides a descriptive message explaining what went wrong
//! during program execution.
use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Incorrect NFT Type, decimals or supply")]
    InvalidNFT,

    #[msg("Insufficient SOL balance in maker's account")]
    NftTransferFailed,

    #[msg("Amount must be greater than zero")]
    InvalidAmount,

    #[msg("Failed to transfer NFT's ownership from Escrow Account")]
    FailedNftTransfer,

    #[msg("Failed to close Escrow account")]
    FailedEscrowClosure,

    #[msg("Failed to retrieve the ownership of NFT from Escrow account")]
    FailedRefundTransfer,

    #[msg("Failed to create a collection")]
    FailedCollectionCreation,

    #[msg("Failed to create an asset")]
    FailedAssetCreation,

    #[msg("Invalid Asset requested to make offer")]
    InvalidAsset,
}
