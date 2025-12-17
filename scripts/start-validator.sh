#!/bin/bash

# Script to start Solana test validator for local development
# This validator runs a local Solana blockchain for testing

set -e

echo "=========================================="
echo "Starting Solana Test Validator"
echo "=========================================="

# Check if Solana CLI is installed
if ! command -v solana &> /dev/null; then
    echo "Error: Solana CLI is not installed."
    echo "Please install it from: https://docs.solana.com/cli/install-solana-cli-tools"
    exit 1
fi

# Set Solana to use localnet
echo "Configuring Solana CLI for localnet..."
solana config set --url http://localhost:8899

# Check if validator is already running
if lsof -Pi :8899 -sTCP:LISTEN -t >/dev/null ; then
    echo "Warning: Port 8899 is already in use."
    echo "A validator might already be running."
    read -p "Do you want to kill the existing process and start a new one? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        echo "Stopping existing validator..."
        pkill -f solana-test-validator || true
        sleep 2
    else
        echo "Exiting. Please stop the existing validator first."
        exit 1
    fi
fi

# Create test-ledger directory if it doesn't exist
mkdir -p test-ledger

echo ""
echo "Starting Solana test validator..."
echo "RPC URL: http://localhost:8899"
echo "WebSocket URL: ws://localhost:8900"
echo ""
echo "Press Ctrl+C to stop the validator"
echo "=========================================="
echo ""

# Start the validator with useful options
# Note: --url is used to clone accounts from devnet/mainnet, not for the validator's RPC
solana-test-validator \
    --ledger test-ledger \
    --url https://api.devnet.solana.com \
    --reset \
    --quiet \
    --limit-ledger-size 50000000 \
    --rpc-port 8899 \
    --faucet-sol 1000000 \
    --clone metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s

