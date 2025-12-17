#!/bin/bash

# Script to airdrop SOL to the default wallet
# This script checks if the wallet exists and creates it if needed

set -e

WALLET_PATH="$HOME/.config/solana/id.json"
AMOUNT=${1:-2}  # Default to 2 SOL if no amount provided

echo "=========================================="
echo "Solana Airdrop"
echo "=========================================="

# Check if Solana CLI is installed
if ! command -v solana &> /dev/null; then
    echo "Error: Solana CLI is not installed."
    exit 1
fi

# Check if wallet exists, create if it doesn't
if [ ! -f "$WALLET_PATH" ]; then
    echo "Wallet not found at $WALLET_PATH"
    echo "Creating new wallet..."
    mkdir -p "$(dirname "$WALLET_PATH")"
    solana-keygen new --outfile "$WALLET_PATH" --no-bip39-passphrase
    echo ""
    echo "Wallet created successfully!"
    echo "Wallet Address: $(solana address)"
    echo ""
fi

# Ensure Solana is configured for localnet
echo "Configuring Solana CLI for localnet..."
solana config set --url http://localhost:8899

# Check if validator is running
if ! lsof -Pi :8899 -sTCP:LISTEN -t >/dev/null 2>&1; then
    echo "Warning: Solana test validator doesn't appear to be running on port 8899"
    echo "Please start the validator first with: npm run solana:validator"
    echo ""
    read -p "Do you want to continue anyway? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

# Get current balance
CURRENT_BALANCE=$(solana balance --lamports 2>/dev/null || echo "0")
echo "Current balance: $CURRENT_BALANCE lamports"

# Perform airdrop
echo ""
echo "Requesting airdrop of $AMOUNT SOL..."
if solana airdrop "$AMOUNT"; then
    echo ""
    echo "Airdrop successful!"
    echo ""
    echo "New balance:"
    solana balance
else
    echo ""
    echo "Airdrop failed. Make sure the validator is running."
    exit 1
fi

