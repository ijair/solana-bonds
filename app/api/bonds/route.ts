import { NextRequest, NextResponse } from 'next/server';
import { query } from '@/lib/database';

// GET /api/bonds - List bond listings
export async function GET(request: NextRequest) {
  try {
    const { searchParams } = new URL(request.url);
    const status = searchParams.get('status') || 'active';

    const bonds = await query(
      'SELECT * FROM bond_listings WHERE status = ? ORDER BY created_at DESC',
      [status]
    );

    return NextResponse.json({ bonds }, { status: 200 });
  } catch (error) {
    console.error('Error fetching bonds:', error);
    return NextResponse.json(
      { error: 'Failed to fetch bonds' },
      { status: 500 }
    );
  }
}

// POST /api/bonds - Create bond listing metadata
export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    const { bond_mint, seller_address, price, quantity } = body;

    // Validate input
    if (!bond_mint || !seller_address || !price || !quantity) {
      return NextResponse.json(
        { error: 'Missing required fields' },
        { status: 400 }
      );
    }

    // Insert bond listing
    const result = await query(
      'INSERT INTO bond_listings (bond_mint, seller_address, price, quantity, available_quantity, status) VALUES (?, ?, ?, ?, ?, ?)',
      [bond_mint, seller_address, price, quantity, quantity, 'active']
    );

    return NextResponse.json(
      {
        message: 'Bond listing created successfully',
        id: (result as any).insertId,
      },
      { status: 201 }
    );
  } catch (error: any) {
    console.error('Error creating bond listing:', error);
    return NextResponse.json(
      { error: 'Failed to create bond listing' },
      { status: 500 }
    );
  }
}

