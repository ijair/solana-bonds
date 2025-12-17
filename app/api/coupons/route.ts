import { NextRequest, NextResponse } from 'next/server';
import { query } from '@/lib/database';

// GET /api/coupons - Get coupon payment history
export async function GET(request: NextRequest) {
  try {
    const { searchParams } = new URL(request.url);
    const bondMint = searchParams.get('bond_mint');

    let sql = 'SELECT * FROM coupon_payments WHERE 1=1';
    const params: any[] = [];

    if (bondMint) {
      sql += ' AND bond_mint = ?';
      params.push(bondMint);
    }

    sql += ' ORDER BY created_at DESC';

    const coupons = await query(sql, params);

    return NextResponse.json({ coupons }, { status: 200 });
  } catch (error) {
    console.error('Error fetching coupons:', error);
    return NextResponse.json(
      { error: 'Failed to fetch coupons' },
      { status: 500 }
    );
  }
}

