use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::errors::BondError;
use crate::state::{BondListing, Escrow, BondListingInitialized};

/// Initialize a new bond listing
/// Creates a PDA account for the bond listing with validation
pub fn initialize_listing(
    ctx: Context<InitializeListing>,
    price_per_bond: u64,
    total_quantity: u64,
    face_value: u64,
    coupon_rate: u16,
    maturity_date: i64,
) -> Result<()> {
    let listing = &mut ctx.accounts.listing;
    let clock = Clock::get()?;
    
    // Input validation
    require!(price_per_bond > 0, BondError::InvalidPrice);
    require!(total_quantity > 0, BondError::InvalidQuantity);
    require!(face_value > 0, BondError::InvalidBondParameters);
    require!(coupon_rate <= 10000, BondError::InvalidBondParameters); // Max 100%
    require!(maturity_date > clock.unix_timestamp, BondError::InvalidBondParameters);
    
    // Validate that seller owns the bond token account
    require!(
        ctx.accounts.seller_bond_account.owner == ctx.accounts.seller.key(),
        BondError::Unauthorized
    );
    
    // Validate that seller has sufficient bonds
    require!(
        ctx.accounts.seller_bond_account.amount >= total_quantity,
        BondError::InsufficientFunds
    );
    
    // Initialize listing
    listing.bond_mint = ctx.accounts.bond_mint.key();
    listing.seller = ctx.accounts.seller.key();
    listing.stablecoin_mint = ctx.accounts.stablecoin_mint.key();
    listing.price_per_bond = price_per_bond;
    listing.total_quantity = total_quantity;
    listing.available_quantity = total_quantity;
    listing.face_value = face_value;
    listing.coupon_rate = coupon_rate;
    listing.maturity_date = maturity_date;
    listing.status = 0; // Active
    listing.created_at = clock.unix_timestamp;
    listing.updated_at = clock.unix_timestamp;
    listing.bump = ctx.bumps.listing;
    
    msg!(
        "Bond listing initialized: Bond={}, Seller={}, Price={}, Quantity={}",
        listing.bond_mint,
        listing.seller,
        price_per_bond,
        total_quantity
    );
    
    // Emit event
    emit!(BondListingInitialized {
        listing: listing.key(),
        bond_mint: listing.bond_mint,
        seller: listing.seller,
        stablecoin_mint: listing.stablecoin_mint,
        price_per_bond: listing.price_per_bond,
        total_quantity: listing.total_quantity,
        face_value: listing.face_value,
        coupon_rate: listing.coupon_rate,
        maturity_date: listing.maturity_date,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct InitializeListing<'info> {
    #[account(
        init,
        payer = seller,
        space = BondListing::LEN,
        seeds = BondListing::seeds(&bond_mint.key(), &seller.key()),
        bump
    )]
    pub listing: Account<'info, BondListing>,
    
    /// Bond token mint
    pub bond_mint: Account<'info, Mint>,
    
    /// Stablecoin mint for payment
    pub stablecoin_mint: Account<'info, Mint>,
    
    /// Seller's bond token account (must hold the bonds being listed)
    #[account(
        constraint = seller_bond_account.mint == bond_mint.key() @ BondError::InvalidBondParameters
    )]
    pub seller_bond_account: Account<'info, TokenAccount>,
    
    /// Seller wallet (signer and payer)
    #[account(mut)]
    pub seller: Signer<'info>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

