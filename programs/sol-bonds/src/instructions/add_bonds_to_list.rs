use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::errors::BondError;
use crate::state::{BondListing, BondsAddedToListing};

/// Add more bonds to an existing listing
/// Only the seller can add bonds to their own listing
pub fn add_bonds_to_list(
    ctx: Context<AddBondsToList>,
    additional_quantity: u64,
) -> Result<()> {
    let listing = &mut ctx.accounts.listing;
    let clock = Clock::get()?;
    
    // Validate seller is the owner
    require!(
        listing.seller == ctx.accounts.seller.key(),
        BondError::Unauthorized
    );
    
    // Validate listing is active
    require!(
        listing.is_active(),
        BondError::BondListingNotFound
    );
    
    // Validate additional quantity
    require!(
        additional_quantity > 0,
        BondError::InvalidQuantity
    );
    
    // Validate seller has sufficient bonds
    require!(
        ctx.accounts.seller_bond_account.amount >= additional_quantity,
        BondError::InsufficientFunds
    );
    
    // Update listing quantities
    listing.total_quantity = listing.total_quantity
        .checked_add(additional_quantity)
        .ok_or(BondError::InvalidQuantity)?;
    
    listing.available_quantity = listing.available_quantity
        .checked_add(additional_quantity)
        .ok_or(BondError::InvalidQuantity)?;
    
    listing.updated_at = clock.unix_timestamp;
    
    msg!(
        "Bonds added to listing: Listing={}, Additional Quantity={}, New Total={}",
        listing.key(),
        additional_quantity,
        listing.total_quantity
    );
    
    // Emit event
    emit!(BondsAddedToListing {
        listing: listing.key(),
        seller: listing.seller,
        additional_quantity,
        new_total_quantity: listing.total_quantity,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct AddBondsToList<'info> {
    #[account(
        mut,
        constraint = listing.seller == seller.key() @ BondError::Unauthorized,
        constraint = listing.is_active() @ BondError::BondListingNotFound
    )]
    pub listing: Account<'info, BondListing>,
    
    /// Bond mint
    pub bond_mint: Account<'info, Mint>,
    
    /// Seller's bond token account
    #[account(
        constraint = seller_bond_account.mint == bond_mint.key() @ BondError::InvalidBondParameters,
        constraint = seller_bond_account.owner == seller.key() @ BondError::Unauthorized
    )]
    pub seller_bond_account: Account<'info, TokenAccount>,
    
    /// Seller wallet (signer)
    pub seller: Signer<'info>,
    
    pub token_program: Program<'info, Token>,
}

