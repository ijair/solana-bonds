import { Connection, PublicKey, Keypair } from '@solana/web3.js';

// Get Solana connection from environment
export function getConnection(): Connection {
  const rpcUrl = process.env.NEXT_PUBLIC_RPC_URL || 'http://localhost:8899';
  return new Connection(rpcUrl, 'confirmed');
}

// Validate Solana address
export function isValidSolanaAddress(address: string): boolean {
  try {
    new PublicKey(address);
    return true;
  } catch {
    return false;
  }
}

// Get network from environment
export function getNetwork(): 'localnet' | 'devnet' | 'mainnet-beta' {
  const network = process.env.NEXT_PUBLIC_SOLANA_NETWORK || 'localnet';
  return network as 'localnet' | 'devnet' | 'mainnet-beta';
}

// Convert lamports to SOL
export function lamportsToSol(lamports: number): number {
  return lamports / 1_000_000_000;
}

// Convert SOL to lamports
export function solToLamports(sol: number): number {
  return Math.floor(sol * 1_000_000_000);
}

