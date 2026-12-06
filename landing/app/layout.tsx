import type { Metadata } from "next";
import { Geist_Mono, Inter } from "next/font/google";
import "./globals.css";

const inter = Inter({
  variable: "--font-inter",
  subsets: ["latin"],
});

const mono = Geist_Mono({
  variable: "--font-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "dotlint — Security-first .env linter built in Rust",
  description:
    "Lint, audit secrets, enforce inline policies, and export .env files safely. Built in Rust.",
  openGraph: {
    title: "dotlint — Security-first .env linter built in Rust",
    description: "Security-first .env linter with inline policies, entropy detection, and safe export.",
    type: "website",
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className={`${inter.variable} ${mono.variable} dark`}>
      <body className="bg-[#0a0a0a] text-white font-sans min-h-screen antialiased">
        {children}
      </body>
    </html>
  );
}
