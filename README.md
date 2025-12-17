# Solana Bonds Platform

A decentralized bonds system built on Solana blockchain that allows users to create, list, purchase bonds, and receive coupon payments.

## Technology Stack

- **Blockchain**: Solana (Anchor Framework)
- **Frontend**: Next.js 16, React 19, TypeScript, Tailwind CSS
- **Database**: MySQL
- **Wallet**: Phantom Wallet Integration

## Project Structure

```
solana-bonos/
├── programs/              # Anchor program
│   └── sol-bonds/
├── app/                  # Next.js app directory
├── lib/                  # Client libraries
├── database/             # Database scripts
└── docs/                 # Documentation
```

## Getting Started

### Prerequisites

- Node.js 18+ and npm
- Rust and Cargo
- Anchor Framework
- Solana CLI
- MySQL 8.0+

### Installation

1. Install dependencies:
```bash
npm install
```

2. Set up environment variables:
```bash
cp .env.example .env.local
# Edit .env.local with your configuration
```

3. Set up the database:
```bash
mysql -u databaseuser -p < database/schema.sql
```

4. Setup and start Solana test validator:
```bash
# Setup Solana configuration (first time only)
npm run solana:setup

# Start validator in a separate terminal
npm run solana:validator

# In another terminal, airdrop SOL to your wallet
npm run solana:airdrop
```
See [docs/solana-setup.md](./docs/solana-setup.md) for detailed instructions.

5. Build Anchor program:
```bash
npm run anchor:build
```

6. Deploy Anchor program:
```bash
npm run anchor:deploy
```

7. Start development server:
```bash
npm run dev
```

## Development Scripts

### Next.js
- `npm run dev` - Start Next.js development server
- `npm run build` - Build for production
- `npm run start` - Start production server
- `npm run lint` - Run ESLint

### Anchor
- `npm run anchor:build` - Build Anchor program
- `npm run anchor:test` - Run Anchor tests
- `npm run anchor:deploy` - Deploy Anchor program

### Solana
- `npm run solana:setup` - Setup Solana configuration and wallet
- `npm run solana:validator` - Start Solana test validator
- `npm run solana:airdrop` - Airdrop SOL to wallet
- `npm run solana:balance` - Check wallet balance

## Environment Variables

See `.env.example` for required environment variables. Copy it to `.env.local` and configure with your values.

## Documentation

Additional documentation is available in the `./docs` directory.

## License

MIT

