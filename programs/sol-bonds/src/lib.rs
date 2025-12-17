use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use errors::BondError;
use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod sol_bonds {
    use super::*;

    /// Initialize the program (placeholder)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Solana Bonds Program Initialized");
        Ok(())
    }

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
        instructions::initialize_listing::initialize_listing(
            ctx,
            price_per_bond,
            total_quantity,
            face_value,
            coupon_rate,
            maturity_date,
        )
    }

    /// Purchase bonds from a listing
    /// Transfers stablecoins to escrow and bonds to buyer
    pub fn purchase_bonds(
        ctx: Context<PurchaseBonds>,
        quantity: u64,
    ) -> Result<()> {
        instructions::purchase_bonds::purchase_bonds(ctx, quantity)
    }

    /// Cancel an active bond listing
    /// Only the seller can cancel their own listing
    pub fn cancel_listing(ctx: Context<CancelListing>) -> Result<()> {
        instructions::cancel_listing::cancel_listing(ctx)
    }

    /// Update the price of an active bond listing
    /// Only the seller can update their own listing
    pub fn update_price(
        ctx: Context<UpdatePrice>,
        new_price: u64,
    ) -> Result<()> {
        instructions::update_price::update_price(ctx, new_price)
    }

    /// Add more bonds to an existing listing
    /// Only the seller can add bonds to their own listing
    pub fn add_bonds_to_list(
        ctx: Context<AddBondsToList>,
        additional_quantity: u64,
    ) -> Result<()> {
        instructions::add_bonds_to_list::add_bonds_to_list(ctx, additional_quantity)
    }

    /// Pay coupon interest to bond holders
    /// Transfers interest from issuer's stablecoin account to bond holders
    pub fn pay_coupon(
        ctx: Context<PayCoupon>,
        payment_amount: u64,
    ) -> Result<()> {
        instructions::pay_coupon::pay_coupon(ctx, payment_amount)
    }
}

#[derive(Accounts)]
pub struct Initialize {}
