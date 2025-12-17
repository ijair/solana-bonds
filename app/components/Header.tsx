'use client';

import Link from 'next/link';

export default function Header() {
  return (
    <header className="border-b border-gray-200 dark:border-gray-800">
      <nav className="container mx-auto px-4 py-4">
        <div className="flex items-center justify-between">
          <Link href="/" className="text-2xl font-bold">
            Solana Bonds
          </Link>
          <div className="flex gap-4">
            <Link href="/token" className="hover:text-blue-600">
              Tokens
            </Link>
            <Link href="/create-token" className="hover:text-blue-600">
              Create Token
            </Link>
            <Link href="/my-bonds" className="hover:text-blue-600">
              My Bonds
            </Link>
            <Link href="/faucet" className="hover:text-blue-600">
              Faucet
            </Link>
          </div>
        </div>
      </nav>
    </header>
  );
}

