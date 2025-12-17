use anchor_lang::prelude::*;

use crate::errors::BondError;
use crate::state::{BondListing, BondListingPriceUpdated};

/// Update the price of an active bond listing
/// Only the seller can update their own listing
pub fn update_price(
    ctx: Context<UpdatePrice>,
    new_price: u64,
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
    
    // Validate new price
    require!(
        new_price > 0,
        BondError::InvalidPrice
    );
    
    // Store old price for event
    let old_price = listing.price_per_bond;
    
    // Update price
    listing.price_per_bond = new_price;
    listing.updated_at = clock.unix_timestamp;
    
    msg!(
        "Bond listing price updated: Listing={}, New Price={}",
        listing.key(),
        new_price
    );
    
    // Emit event
    emit!(BondListingPriceUpdated {
        listing: listing.key(),
        seller: listing.seller,
        old_price,
        new_price,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct UpdatePrice<'info> {
    #[account(
        mut,
        constraint = listing.seller == seller.key() @ BondError::Unauthorized,
        constraint = listing.is_active() @ BondError::BondListingNotFound
    )]
    pub listing: Account<'info, BondListing>,
    
    /// Seller wallet (signer)
    pub seller: Signer<'info>,
}

