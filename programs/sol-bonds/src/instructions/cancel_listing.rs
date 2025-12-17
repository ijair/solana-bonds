use anchor_lang::prelude::*;

use crate::errors::BondError;
use crate::state::{BondListing, BondListingCancelled};

/// Cancel an active bond listing
/// Only the seller can cancel their own listing
pub fn cancel_listing(ctx: Context<CancelListing>) -> Result<()> {
    let listing = &mut ctx.accounts.listing;
    let clock = Clock::get()?;
    
    // Validate seller is the owner
    require!(
        listing.seller == ctx.accounts.seller.key(),
        BondError::Unauthorized
    );
    
    // Validate listing is not already cancelled
    require!(
        listing.status != 1,
        BondError::ListingCancelled
    );
    
    // Update listing status
    listing.status = 1; // Cancelled
    listing.updated_at = clock.unix_timestamp;
    
    msg!(
        "Bond listing cancelled: Listing={}, Seller={}",
        listing.key(),
        listing.seller
    );
    
    // Emit event
    emit!(BondListingCancelled {
        listing: listing.key(),
        seller: listing.seller,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct CancelListing<'info> {
    #[account(
        mut,
        constraint = listing.seller == seller.key() @ BondError::Unauthorized,
        constraint = listing.status != 1 @ BondError::ListingCancelled
    )]
    pub listing: Account<'info, BondListing>,
    
    /// Seller wallet (signer)
    pub seller: Signer<'info>,
}

