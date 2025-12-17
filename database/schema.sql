-- Solana Bonds Database Schema
-- MySQL Database Schema for Solana Bonds Platform

CREATE DATABASE IF NOT EXISTS sol_bonds;
USE sol_bonds;

-- Tokens table: stores metadata for stablecoins and bonds
CREATE TABLE IF NOT EXISTS tokens (
    id INT AUTO_INCREMENT PRIMARY KEY,
    mint_address VARCHAR(44) NOT NULL UNIQUE,
    type ENUM('stablecoin', 'bond') NOT NULL,
    name VARCHAR(255) NOT NULL,
    symbol VARCHAR(50) NOT NULL,
    decimals TINYINT NOT NULL DEFAULT 9,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_mint_address (mint_address),
    INDEX idx_type (type)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Bond listings table: stores bond listing metadata
CREATE TABLE IF NOT EXISTS bond_listings (
    id INT AUTO_INCREMENT PRIMARY KEY,
    bond_mint VARCHAR(44) NOT NULL,
    seller_address VARCHAR(44) NOT NULL,
    price DECIMAL(20, 9) NOT NULL,
    quantity DECIMAL(20, 9) NOT NULL,
    available_quantity DECIMAL(20, 9) NOT NULL,
    status ENUM('active', 'cancelled', 'sold_out') DEFAULT 'active',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (bond_mint) REFERENCES tokens(mint_address) ON DELETE CASCADE,
    INDEX idx_bond_mint (bond_mint),
    INDEX idx_seller_address (seller_address),
    INDEX idx_status (status)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Bond purchases table: stores purchase history
CREATE TABLE IF NOT EXISTS bond_purchases (
    id INT AUTO_INCREMENT PRIMARY KEY,
    listing_id INT NOT NULL,
    buyer_address VARCHAR(44) NOT NULL,
    quantity DECIMAL(20, 9) NOT NULL,
    price DECIMAL(20, 9) NOT NULL,
    transaction_signature VARCHAR(88) NOT NULL UNIQUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (listing_id) REFERENCES bond_listings(id) ON DELETE CASCADE,
    INDEX idx_listing_id (listing_id),
    INDEX idx_buyer_address (buyer_address),
    INDEX idx_transaction_signature (transaction_signature)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Coupon payments table: stores coupon payment history
CREATE TABLE IF NOT EXISTS coupon_payments (
    id INT AUTO_INCREMENT PRIMARY KEY,
    bond_mint VARCHAR(44) NOT NULL,
    payment_amount DECIMAL(20, 9) NOT NULL,
    interest_rate DECIMAL(5, 4) NOT NULL,
    transaction_signature VARCHAR(88) NOT NULL UNIQUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (bond_mint) REFERENCES tokens(mint_address) ON DELETE CASCADE,
    INDEX idx_bond_mint (bond_mint),
    INDEX idx_transaction_signature (transaction_signature),
    INDEX idx_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Transactions table: stores all transaction metadata
CREATE TABLE IF NOT EXISTS transactions (
    id INT AUTO_INCREMENT PRIMARY KEY,
    transaction_signature VARCHAR(88) NOT NULL UNIQUE,
    transaction_type ENUM('create_token', 'create_bond', 'list_bond', 'purchase_bond', 'cancel_listing', 'update_price', 'add_bonds', 'pay_coupon') NOT NULL,
    user_address VARCHAR(44) NOT NULL,
    status ENUM('pending', 'confirmed', 'failed') DEFAULT 'pending',
    metadata JSON,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_transaction_signature (transaction_signature),
    INDEX idx_user_address (user_address),
    INDEX idx_transaction_type (transaction_type),
    INDEX idx_status (status),
    INDEX idx_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

