use anchor_lang::prelude::*;

#[error_code]
pub enum BondError {
    #[msg("Invalid bond parameters")]
    InvalidBondParameters,
    
    #[msg("Insufficient funds")]
    InsufficientFunds,
    
    #[msg("Bond listing not found")]
    BondListingNotFound,
    
    #[msg("Unauthorized access")]
    Unauthorized,
    
    #[msg("Invalid price")]
    InvalidPrice,
    
    #[msg("Invalid quantity")]
    InvalidQuantity,
    
    #[msg("Listing already cancelled")]
    ListingCancelled,
    
    #[msg("Invalid coupon payment")]
    InvalidCouponPayment,
}

