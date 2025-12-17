# Solana Test Validator Setup Guide

This guide explains how to set up and use the Solana test validator for local development.

## Prerequisites

- Solana CLI installed (version 3.0+)
- Rust and Cargo installed
- Anchor Framework installed

## Quick Start

### 1. Setup Solana Configuration

Run the setup script to configure Solana for local development:

```bash
npm run solana:setup
# or
./scripts/setup-solana.sh
```

This script will:
- Configure Solana CLI to use localnet
- Create a wallet if it doesn't exist
- Display your wallet address
- Show current configuration

### 2. Start the Test Validator

In a **separate terminal**, start the Solana test validator:

```bash
npm run solana:validator
# or
./scripts/start-validator.sh
```

The validator will:
- Start on `http://localhost:8899` (RPC)
- Start WebSocket on `ws://localhost:8900`
- Reset the ledger on each start
- Provide 1,000,000 SOL to the faucet
- Clone necessary accounts (like Metaplex)

**Important:** Keep this terminal open while developing. The validator must be running for your application to work.

### 3. Airdrop SOL to Your Wallet

Once the validator is running, in a **new terminal**, airdrop SOL to your wallet:

```bash
npm run solana:airdrop
# or
solana airdrop 2
```

Check your balance:

```bash
npm run solana:balance
# or
solana balance
```

## Manual Setup

If you prefer to set up manually:

### Configure Solana CLI

```bash
# Set to use localnet
solana config set --url localhost

# Verify configuration
solana config get
```

### Create Wallet (if needed)

```bash
# Create a new wallet
solana-keygen new --outfile ~/.config/solana/id.json

# Get your wallet address
solana address
```

### Start Test Validator

```bash
# Basic start
solana-test-validator --ledger test-ledger

# With options (recommended)
solana-test-validator \
    --ledger test-ledger \
    --url https://api.devnet.solana.com \
    --reset \
    --quiet \
    --limit-ledger-size 50000000 \
    --rpc-port 8899 \
    --faucet-sol 1000000 \
    --clone metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s
```

**Note:** The `--url` flag is used to specify where to clone accounts from (devnet/mainnet), not for the validator's RPC endpoint. The validator's RPC will always be on `http://localhost:8899`.

### Airdrop SOL

```bash
# Airdrop 2 SOL (or any amount)
solana airdrop 2

# Check balance
solana balance
```

## Validator Options Explained

- `--reset`: Clears the ledger on each start (fresh state)
- `--quiet`: Reduces output verbosity
- `--limit-ledger-size 50000000`: Limits ledger size to ~50MB
- `--rpc-port 8899`: Sets RPC port (default is 8899)
- `--faucet-sol 1000000`: Amount of SOL available for airdrops
- `--clone metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s`: Clones Metaplex program account

## Environment Variables

Make sure your `.env.local` has the correct configuration:

```env
SOLANA_RPC_URL=http://localhost:8899
NEXT_PUBLIC_SOLANA_NETWORK=localnet
NEXT_PUBLIC_RPC_URL=http://localhost:8899
```

## Troubleshooting

### Port Already in Use

If port 8899 is already in use:

```bash
# Find the process using port 8899
lsof -i :8899

# Kill the process
kill -9 <PID>

# Or use the script which handles this automatically
./scripts/start-validator.sh
```

### Validator Not Responding

1. Check if validator is running:
   ```bash
   solana cluster-version
   ```

2. Restart the validator:
   ```bash
   # Stop current validator (Ctrl+C)
   # Then restart
   ./scripts/start-validator.sh
   ```

### Insufficient SOL

If you run out of SOL:

```bash
# Airdrop more SOL
solana airdrop 10
```

### Wallet Not Found

If you get wallet errors:

```bash
# Check wallet path
solana config get

# Create new wallet if needed
solana-keygen new --outfile ~/.config/solana/id.json
```

## Development Workflow

1. **Start the validator** (in terminal 1):
   ```bash
   npm run solana:validator
   ```

2. **Build and deploy your program** (in terminal 2):
   ```bash
   npm run anchor:build
   npm run anchor:deploy
   ```

3. **Start your Next.js app** (in terminal 3):
   ```bash
   npm run dev
   ```

## Useful Commands

```bash
# Check Solana version
solana --version

# Check cluster version
solana cluster-version

# Get wallet address
solana address

# Check balance
solana balance

# View account info
solana account <address>

# View program account
solana program show <program-id>
```

## Next Steps

After setting up the validator:

1. Build your Anchor program: `npm run anchor:build`
2. Deploy your program: `npm run anchor:deploy`
3. Start your development server: `npm run dev`

## Additional Resources

- [Solana CLI Documentation](https://docs.solana.com/cli)
- [Solana Test Validator Guide](https://docs.solana.com/developing/test-validator)
- [Anchor Framework Documentation](https://www.anchor-lang.com/)

