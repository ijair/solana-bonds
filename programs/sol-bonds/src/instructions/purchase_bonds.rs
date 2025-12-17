use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::errors::BondError;
use crate::state::{BondListing, Escrow, BondsPurchased};

/// Purchase bonds from a listing
/// Transfers stablecoins to escrow and bonds to buyer
pub fn purchase_bonds(
    ctx: Context<PurchaseBonds>,
    quantity: u64,
) -> Result<()> {
    let listing = &mut ctx.accounts.listing;
    let clock = Clock::get()?;
    
    // Validate listing is active
    require!(listing.is_active(), BondError::BondListingNotFound);
    require!(listing.has_available_quantity(quantity), BondError::InsufficientFunds);
    
    // Calculate total price
    let total_price = listing.price_per_bond
        .checked_mul(quantity)
        .ok_or(BondError::InvalidPrice)?;
    
    // Validate buyer has sufficient stablecoins
    require!(
        ctx.accounts.buyer_stablecoin_account.amount >= total_price,
        BondError::InsufficientFunds
    );
    
    // Validate seller has sufficient bonds
    require!(
        ctx.accounts.seller_bond_account.amount >= quantity,
        BondError::InsufficientFunds
    );
    
    // Transfer stablecoins from buyer to escrow
    let cpi_accounts = Transfer {
        from: ctx.accounts.buyer_stablecoin_account.to_account_info(),
        to: ctx.accounts.escrow_stablecoin_account.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token::transfer(cpi_ctx, total_price)?;
    
    // Transfer bonds from seller to buyer
    // Note: This assumes seller_bond_account is owned by the listing PDA
    // In a production system, you might want the seller to delegate authority
    let seeds = &[
        b"bond_listing",
        listing.bond_mint.as_ref(),
        listing.seller.as_ref(),
        &[listing.bump],
    ];
    let signer = &[&seeds[..]];
    
    let cpi_accounts = Transfer {
        from: ctx.accounts.seller_bond_account.to_account_info(),
        to: ctx.accounts.buyer_bond_account.to_account_info(),
        authority: ctx.accounts.listing.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    token::transfer(cpi_ctx, quantity)?;
    
    // Update listing
    listing.available_quantity = listing.available_quantity
        .checked_sub(quantity)
        .ok_or(BondError::InvalidQuantity)?;
    
    if listing.available_quantity == 0 {
        listing.status = 2; // Sold Out
    }
    
    listing.updated_at = clock.unix_timestamp;
    
    // Initialize or update escrow
    let escrow = &mut ctx.accounts.escrow;
    escrow.listing = listing.key();
    escrow.buyer = ctx.accounts.buyer.key();
    escrow.stablecoin_account = ctx.accounts.escrow_stablecoin_account.key();
    escrow.amount = escrow.amount
        .checked_add(total_price)
        .ok_or(BondError::InvalidPrice)?;
    escrow.created_at = clock.unix_timestamp;
    escrow.bump = ctx.bumps.escrow;
    
    msg!(
        "Bonds purchased: Listing={}, Buyer={}, Quantity={}, Total Price={}",
        listing.key(),
        ctx.accounts.buyer.key(),
        quantity,
        total_price
    );
    
    // Emit event
    emit!(BondsPurchased {
        listing: listing.key(),
        buyer: ctx.accounts.buyer.key(),
        quantity,
        total_price,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct PurchaseBonds<'info> {
    #[account(
        mut,
        constraint = listing.is_active() @ BondError::BondListingNotFound
    )]
    pub listing: Account<'info, BondListing>,
    
    #[account(
        init_if_needed,
        payer = buyer,
        space = Escrow::LEN,
        seeds = Escrow::seeds(&listing.key(), &buyer.key()),
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    
    /// Bond mint
    pub bond_mint: Account<'info, Mint>,
    
    /// Stablecoin mint
    pub stablecoin_mint: Account<'info, Mint>,
    
    /// Seller's bond token account
    /// NOTE: This account must be owned by the listing PDA to allow transfers
    /// The seller should transfer bonds to a listing PDA-owned token account when creating the listing
    #[account(
        mut,
        constraint = seller_bond_account.mint == bond_mint.key() @ BondError::InvalidBondParameters,
        constraint = seller_bond_account.owner == listing.key() @ BondError::Unauthorized
    )]
    pub seller_bond_account: Account<'info, TokenAccount>,
    
    /// Buyer's bond token account
    #[account(
        mut,
        constraint = buyer_bond_account.mint == bond_mint.key() @ BondError::InvalidBondParameters,
        constraint = buyer_bond_account.owner == buyer.key() @ BondError::Unauthorized
    )]
    pub buyer_bond_account: Account<'info, TokenAccount>,
    
    /// Buyer's stablecoin account
    #[account(
        mut,
        constraint = buyer_stablecoin_account.mint == stablecoin_mint.key() @ BondError::InvalidBondParameters,
        constraint = buyer_stablecoin_account.owner == buyer.key() @ BondError::Unauthorized
    )]
    pub buyer_stablecoin_account: Account<'info, TokenAccount>,
    
    /// Escrow stablecoin account (owned by listing PDA)
    #[account(
        mut,
        constraint = escrow_stablecoin_account.mint == stablecoin_mint.key() @ BondError::InvalidBondParameters,
        constraint = escrow_stablecoin_account.owner == listing.key() @ BondError::Unauthorized
    )]
    pub escrow_stablecoin_account: Account<'info, TokenAccount>,
    
    /// Buyer wallet (signer)
    #[account(mut)]
    pub buyer: Signer<'info>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

