import { NextRequest, NextResponse } from 'next/server';
import { query } from '@/lib/database';

// GET /api/tokens - List all tokens
export async function GET(request: NextRequest) {
  try {
    const tokens = await query(
      'SELECT * FROM tokens ORDER BY created_at DESC'
    );
    return NextResponse.json({ tokens }, { status: 200 });
  } catch (error) {
    console.error('Error fetching tokens:', error);
    return NextResponse.json(
      { error: 'Failed to fetch tokens' },
      { status: 500 }
    );
  }
}

// POST /api/tokens - Create token metadata
export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { mint_address, type, name, symbol, decimals } = body;

    // Validate input
    if (!mint_address || !type || !name || !symbol) {
      return NextResponse.json(
        { error: 'Missing required fields' },
        { status: 400 }
      );
    }

    // Insert token
    const result = await query(
      'INSERT INTO tokens (mint_address, type, name, symbol, decimals) VALUES (?, ?, ?, ?, ?)',
      [mint_address, type, name, symbol, decimals || 9]
    );

    return NextResponse.json(
      { message: 'Token created successfully', id: (result as any).insertId },
      { status: 201 }
    );
  } catch (error: any) {
    console.error('Error creating token:', error);
    if (error.code === 'ER_DUP_ENTRY') {
      return NextResponse.json(
        { error: 'Token already exists' },
        { status: 409 }
      );
    }
    return NextResponse.json(
      { error: 'Failed to create token' },
      { status: 500 }
    );
  }
}

