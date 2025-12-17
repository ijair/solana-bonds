#!/bin/bash

# Setup script for Solana Bonds development environment

echo "Setting up Solana Bonds development environment..."

# Create .env.local if it doesn't exist
if [ ! -f .env.local ]; then
    if [ -f .env.example ]; then
        echo "Creating .env.local from .env.example..."
        cp .env.example .env.local
    else
        echo "Creating .env.local from template..."
        cat > .env.local << EOF
# Database Configuration
DATABASE_HOST=localhost
DATABASE_PORT=3306
DATABASE_USER=databaseuser
DATABASE_PASSWORD=Admin&1234567
DATABASE_NAME=sol_bonds

# Solana Configuration
SOLANA_RPC_URL=http://localhost:8899
ANCHOR_PROGRAM_ID=Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS
ANCHOR_WALLET=~/.config/solana/id.json

# Next.js Public Variables
NEXT_PUBLIC_SOLANA_NETWORK=localnet
NEXT_PUBLIC_RPC_URL=http://localhost:8899
EOF
        echo ".env.local created successfully!"
    fi
else
    echo ".env.local already exists, skipping..."
fi

echo "Environment setup complete!"

