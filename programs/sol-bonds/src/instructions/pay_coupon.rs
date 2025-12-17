use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::errors::BondError;
use crate::state::{BondListing, CouponPaymentMade};

/// Pay coupon interest to bond holders
/// Transfers interest from issuer's stablecoin account to bond holders
pub fn pay_coupon(
    ctx: Context<PayCoupon>,
    payment_amount: u64,
) -> Result<()> {
    let listing = &ctx.accounts.listing;
    let clock = Clock::get()?;
    
    // Validate listing exists
    require!(
        listing.bond_mint == ctx.accounts.bond_mint.key(),
        BondError::BondListingNotFound
    );
    
    // Validate payment amount
    require!(
        payment_amount > 0,
        BondError::InvalidCouponPayment
    );
    
    // Validate issuer has sufficient stablecoins
    require!(
        ctx.accounts.issuer_stablecoin_account.amount >= payment_amount,
        BondError::InsufficientFunds
    );
    
    // Calculate interest per bond
    // Interest = (face_value * coupon_rate) / 10000 / number_of_periods
    // For simplicity, we'll use the payment_amount directly per bond
    let bonds_outstanding = listing.total_quantity
        .checked_sub(listing.available_quantity)
        .ok_or(BondError::InvalidQuantity)?;
    
    require!(
        bonds_outstanding > 0,
        BondError::InvalidCouponPayment
    );
    
    // Calculate payment per bond
    let payment_per_bond = payment_amount
        .checked_div(bonds_outstanding)
        .ok_or(BondError::InvalidCouponPayment)?;
    
    // Transfer stablecoins from issuer to bond holder
    let cpi_accounts = Transfer {
        from: ctx.accounts.issuer_stablecoin_account.to_account_info(),
        to: ctx.accounts.bond_holder_stablecoin_account.to_account_info(),
        authority: ctx.accounts.issuer.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    
    // Calculate total payment for this bond holder
    let bond_holder_payment = payment_per_bond
        .checked_mul(ctx.accounts.bond_holder_account.amount)
        .ok_or(BondError::InvalidCouponPayment)?;
    
    token::transfer(cpi_ctx, bond_holder_payment)?;
    
    msg!(
        "Coupon payment made: Bond={}, Payment Amount={}, Bonds Outstanding={}, Payment Per Bond={}",
        listing.bond_mint,
        payment_amount,
        bonds_outstanding,
        payment_per_bond
    );
    
    // Emit event
    emit!(CouponPaymentMade {
        bond_mint: listing.bond_mint,
        bond_holder: ctx.accounts.bond_holder_account.owner,
        payment_amount: bond_holder_payment,
        bonds_held: ctx.accounts.bond_holder_account.amount,
        timestamp: clock.unix_timestamp,
    });
    
    Ok(())
}

#[derive(Accounts)]
pub struct PayCoupon<'info> {
    /// Bond listing
    pub listing: Account<'info, BondListing>,
    
    /// Bond mint
    pub bond_mint: Account<'info, Mint>,
    
    /// Stablecoin mint
    pub stablecoin_mint: Account<'info, Mint>,
    
    /// Issuer's stablecoin account (pays the coupon)
    #[account(
        mut,
        constraint = issuer_stablecoin_account.mint == stablecoin_mint.key() @ BondError::InvalidBondParameters,
        constraint = issuer_stablecoin_account.owner == issuer.key() @ BondError::Unauthorized
    )]
    pub issuer_stablecoin_account: Account<'info, TokenAccount>,
    
    /// Bond holder's stablecoin account (receives the coupon)
    #[account(
        mut,
        constraint = bond_holder_stablecoin_account.mint == stablecoin_mint.key() @ BondError::InvalidBondParameters
    )]
    pub bond_holder_stablecoin_account: Account<'info, TokenAccount>,
    
    /// Bond holder's bond token account (to calculate payment amount)
    #[account(
        constraint = bond_holder_account.mint == bond_mint.key() @ BondError::InvalidBondParameters
    )]
    pub bond_holder_account: Account<'info, TokenAccount>,
    
    /// Issuer wallet (signer)
    #[account(mut)]
    pub issuer: Signer<'info>,
    
    pub token_program: Program<'info, Token>,
}

