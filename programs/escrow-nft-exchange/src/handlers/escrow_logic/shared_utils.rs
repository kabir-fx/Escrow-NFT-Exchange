//! # Shared Utilities
//!
//! This module contains common utility functions used across multiple
//! instruction handlers. This function encapsulates account closing logic.

use anchor_lang::prelude::*;

/// Closes the escrow account and sends the rent to the specified destination account.
///
/// This function closes the escrow account and recovers the rent lamports.
///
/// # Arguments
///
/// * `escrow_account` - The escrow account to close
/// * `destination` - Account to receive the recovered rent
pub fn close_escrow_account<'info>(
    escrow_account: &AccountInfo<'info>,
    destination: &AccountInfo<'info>,
) -> Result<()> {
    // Transfer all lamports from escrow to destination directly
    // Since our program owns the PDA, we can modify its lamports
    let lamports = escrow_account.get_lamports();
    **escrow_account.try_borrow_mut_lamports()? = 0;
    **destination.try_borrow_mut_lamports()? += lamports;

    Ok(())
}
