#!/bin/bash

# Script to setup Solana wallet and configuration for local development

set -e

echo "=========================================="
echo "Setting up Solana for Local Development"
echo "=========================================="

# Check if Solana CLI is installed
if ! command -v solana &> /dev/null; then
    echo "Error: Solana CLI is not installed."
    echo ""
    echo "To install Solana CLI, run:"
    echo "  sh -c \"\$(curl -sSfL https://release.solana.com/stable/install)\""
    echo ""
    echo "Or visit: https://docs.solana.com/cli/install-solana-cli-tools"
    exit 1
fi

echo "Solana CLI version:"
solana --version
echo ""

# Set Solana to use localnet
echo "Configuring Solana CLI for localnet..."
solana config set --url http://localhost:8899
echo ""

# Check if wallet exists
WALLET_PATH="$HOME/.config/solana/id.json"

if [ ! -f "$WALLET_PATH" ]; then
    echo "Creating new Solana wallet..."
    solana-keygen new --outfile "$WALLET_PATH" --no-bip39-passphrase
    echo ""
    echo "Wallet created at: $WALLET_PATH"
else
    echo "Wallet already exists at: $WALLET_PATH"
fi

# Get wallet address
WALLET_ADDRESS=$(solana address)
echo ""
echo "Wallet Address: $WALLET_ADDRESS"
echo ""

# Show current configuration
echo "Current Solana configuration:"
solana config get
echo ""

# Instructions for test validator
echo "=========================================="
echo "Next Steps:"
echo "=========================================="
echo "1. Start the test validator in a separate terminal:"
echo "   ./scripts/start-validator.sh"
echo ""
echo "2. Airdrop SOL to your wallet (after validator starts):"
echo "   solana airdrop 2"
echo ""
echo "3. Check your balance:"
echo "   solana balance"
echo ""
echo "4. Build and deploy your Anchor program:"
echo "   npm run anchor:build"
echo "   npm run anchor:deploy"
echo ""

