import { NextRequest, NextResponse } from 'next/server';
import { query } from '@/lib/database';

// GET /api/transactions - Get transaction history
export async function GET(request: NextRequest) {
  try {
    const { searchParams } = new URL(request.url);
    const userAddress = searchParams.get('user_address');
    const transactionType = searchParams.get('type');

    let sql = 'SELECT * FROM transactions WHERE 1=1';
    const params: any[] = [];

    if (userAddress) {
      sql += ' AND user_address = ?';
      params.push(userAddress);
    }

    if (transactionType) {
      sql += ' AND transaction_type = ?';
      params.push(transactionType);
    }

    sql += ' ORDER BY created_at DESC LIMIT 100';

    const transactions = await query(sql, params);

    return NextResponse.json({ transactions }, { status: 200 });
  } catch (error) {
    console.error('Error fetching transactions:', error);
    return NextResponse.json(
      { error: 'Failed to fetch transactions' },
      { status: 500 }
    );
  }
}

