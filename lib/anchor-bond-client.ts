import { Connection, PublicKey } from '@solana/web3.js';
import { Program, AnchorProvider, Wallet, Idl } from '@coral-xyz/anchor';
import { getConnection } from './solana-client';

// Program ID from Anchor.toml
const PROGRAM_ID = new PublicKey('Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS');

// Get Anchor program instance
// Note: IDL will be available after running 'anchor build'
export function getProgram(wallet: Wallet): Program {
  const connection = getConnection();
  const provider = new AnchorProvider(connection, wallet, {
    commitment: 'confirmed',
  });
  
  // IDL will be loaded dynamically after anchor build
  // For now, return a placeholder that will be replaced after build
  try {
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const idl = require('../programs/sol-bonds/target/idl/sol_bonds.json');
    return new Program(idl as Idl, provider);
  } catch (error) {
    // IDL not built yet - this is expected during initial setup
    throw new Error('Anchor program IDL not found. Please run "anchor build" first.');
  }
}

// Get program ID
export function getProgramId(): PublicKey {
  return PROGRAM_ID;
}

