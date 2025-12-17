import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Solana Bonds",
  description: "Decentralized bonds system on Solana blockchain",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}

