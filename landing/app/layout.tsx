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
  title: "envdoctor — .env file linter built in Rust",
  description:
    "A fast, opinionated .env file linter, validator & diff tool. Catch mistakes before they break production.",
  openGraph: {
    title: "envdoctor — .env file linter built in Rust",
    description: "Catch .env mistakes before they break production.",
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
