use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

/// BondListing PDA structure
/// Stores information about a bond listing for sale
#[account]
pub struct BondListing {
    /// The bond token mint address
    pub bond_mint: Pubkey,
    
    /// The seller's wallet address
    pub seller: Pubkey,
    
    /// The stablecoin mint address used for payment
    pub stablecoin_mint: Pubkey,
    
    /// Price per bond in stablecoin (with decimals)
    pub price_per_bond: u64,
    
    /// Total quantity of bonds available for sale
    pub total_quantity: u64,
    
    /// Remaining quantity available for purchase
    pub available_quantity: u64,
    
    /// Face value of each bond (with decimals)
    pub face_value: u64,
    
    /// Annual coupon rate in basis points (e.g., 500 = 5%)
    pub coupon_rate: u16,
    
    /// Maturity date as Unix timestamp
    pub maturity_date: i64,
    
    /// Listing status: 0 = Active, 1 = Cancelled, 2 = Sold Out
    pub status: u8,
    
    /// Timestamp when listing was created
    pub created_at: i64,
    
    /// Timestamp when listing was last updated
    pub updated_at: i64,
    
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl BondListing {
    pub const LEN: usize = 8 + // discriminator
        32 + // bond_mint
        32 + // seller
        32 + // stablecoin_mint
        8 +  // price_per_bond
        8 +  // total_quantity
        8 +  // available_quantity
        8 +  // face_value
        2 +  // coupon_rate
        8 +  // maturity_date
        1 +  // status
        8 +  // created_at
        8 +  // updated_at
        1;   // bump
    
    /// Seeds for PDA derivation: ["bond_listing", bond_mint, seller]
    pub fn seeds(bond_mint: &Pubkey, seller: &Pubkey) -> [&[u8]; 3] {
        [b"bond_listing", bond_mint.as_ref(), seller.as_ref()]
    }
    
    /// Validate that the listing is active
    pub fn is_active(&self) -> bool {
        self.status == 0 && self.available_quantity > 0
    }
    
    /// Validate that the listing has available quantity
    pub fn has_available_quantity(&self, requested: u64) -> bool {
        self.available_quantity >= requested
    }
}

/// Escrow PDA structure
/// Holds stablecoin funds in escrow during bond purchase
#[account]
pub struct Escrow {
    /// The bond listing this escrow is associated with
    pub listing: Pubkey,
    
    /// The buyer's wallet address
    pub buyer: Pubkey,
    
    /// The stablecoin token account holding the escrowed funds
    pub stablecoin_account: Pubkey,
    
    /// Amount of stablecoins in escrow (with decimals)
    pub amount: u64,
    
    /// Timestamp when escrow was created
    pub created_at: i64,
    
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl Escrow {
    pub const LEN: usize = 8 + // discriminator
        32 + // listing
        32 + // buyer
        32 + // stablecoin_account
        8 +  // amount
        8 +  // created_at
        1;   // bump
    
    /// Seeds for PDA derivation: ["escrow", listing, buyer]
    pub fn seeds(listing: &Pubkey, buyer: &Pubkey) -> [&[u8]; 3] {
        [b"escrow", listing.as_ref(), buyer.as_ref()]
    }
}

/// Event emitted when a bond listing is initialized
#[event]
pub struct BondListingInitialized {
    pub listing: Pubkey,
    pub bond_mint: Pubkey,
    pub seller: Pubkey,
    pub stablecoin_mint: Pubkey,
    pub price_per_bond: u64,
    pub total_quantity: u64,
    pub face_value: u64,
    pub coupon_rate: u16,
    pub maturity_date: i64,
    pub timestamp: i64,
}

/// Event emitted when bonds are purchased
#[event]
pub struct BondsPurchased {
    pub listing: Pubkey,
    pub buyer: Pubkey,
    pub quantity: u64,
    pub total_price: u64,
    pub timestamp: i64,
}

/// Event emitted when a listing is cancelled
#[event]
pub struct BondListingCancelled {
    pub listing: Pubkey,
    pub seller: Pubkey,
    pub timestamp: i64,
}

/// Event emitted when listing price is updated
#[event]
pub struct BondListingPriceUpdated {
    pub listing: Pubkey,
    pub seller: Pubkey,
    pub old_price: u64,
    pub new_price: u64,
    pub timestamp: i64,
}

/// Event emitted when bonds are added to a listing
#[event]
pub struct BondsAddedToListing {
    pub listing: Pubkey,
    pub seller: Pubkey,
    pub additional_quantity: u64,
    pub new_total_quantity: u64,
    pub timestamp: i64,
}

/// Event emitted when a coupon payment is made
#[event]
pub struct CouponPaymentMade {
    pub bond_mint: Pubkey,
    pub bond_holder: Pubkey,
    pub payment_amount: u64,
    pub bonds_held: u64,
    pub timestamp: i64,
}
