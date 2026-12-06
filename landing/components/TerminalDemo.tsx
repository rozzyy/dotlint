"use client";

import { useState, useEffect, useCallback } from "react";

interface TerminalLine {
  text: string;
  color?: string;
}

interface Demo {
  command: string;
  output: TerminalLine[];
}

const demos: Demo[] = [
  {
    command: "dotlint check .env --strict",
    output: [
      { text: "✓ 24 variables loaded", color: "text-green-400" },
      { text: "⚠ LINE 7: DB_HOST has empty value", color: "text-yellow-400" },
      {
        text: "✗ LINE 12: Duplicate key DATABASE_URL (first seen line 3)",
        color: "text-red-400",
      },
      {
        text: "✗ LINE 15: API_KEY is required (policy: required)",
        color: "text-red-400",
      },
      {
        text: "⚠ LINE 18: DATABSE_URL looks like a typo for DATABASE_URL",
        color: "text-yellow-400",
      },
      { text: "" },
      { text: "Result: 2 errors, 2 warnings" },
    ],
  },
  {
    command: "dotlint audit .env",
    output: [
      { text: "🔒 Security Audit", color: "text-white font-bold" },
      {
        text: "✗ LINE 5: AWS_SECRET_ACCESS_KEY contains an AWS secret",
        color: "text-red-400",
      },
      {
        text: "⚠ LINE 8: JWT_TOKEN has high entropy (4.9 bits) — possible secret",
        color: "text-yellow-400",
      },
      {
        text: "⚠ LINE 12: DB_PASSWORD value is less than 8 characters",
        color: "text-yellow-400",
      },
      {
        text: "⚠ .env may not be gitignored — add '.env' to .gitignore",
        color: "text-yellow-400",
      },
      { text: "" },
      {
        text: "Risk: HIGH — 1 secret detected, 1 weak credential",
        color: "text-red-400 font-bold",
      },
    ],
  },
  {
    command: "dotlint strip .env -o .env.example",
    output: [
      { text: "# Database", color: "text-gray-500" },
      { text: "DATABASE_URL=", color: "text-gray-300" },
      { text: "DB_PASSWORD=", color: "text-gray-300" },
      { text: "" },
      { text: "# API Keys", color: "text-gray-500" },
      { text: "API_KEY=", color: "text-gray-300" },
      { text: "STRIPE_SECRET=", color: "text-gray-300" },
      { text: "" },
      { text: "Wrote .env.example (12 keys stripped)", color: "text-green-400" },
    ],
  },
  {
    command: "dotlint export .env k8s",
    output: [
      { text: "⚠ 2 secret value(s) masked in output", color: "text-yellow-400" },
      { text: "apiVersion: v1", color: "text-cyan-400" },
      { text: "kind: ConfigMap", color: "text-cyan-400" },
      { text: "metadata:", color: "text-gray-300" },
      { text: '  name: app-config', color: "text-gray-300" },
      { text: "data:", color: "text-gray-300" },
      { text: '  DATABASE_URL: "post..."', color: "text-gray-300" },
      { text: '  API_KEY: "sk-p..."', color: "text-yellow-400" },
      { text: '  PORT: "8080"', color: "text-gray-300" },
    ],
  },
];

export default function TerminalDemo() {
  const [activeTab, setActiveTab] = useState(0);
  const [typedCommand, setTypedCommand] = useState("");
  const [showOutput, setShowOutput] = useState(false);

  const animateCommand = useCallback(() => {
    const cmd = demos[activeTab].command;
    setTypedCommand("");
    setShowOutput(false);
    let i = 0;
    const interval = setInterval(() => {
      i++;
      setTypedCommand(cmd.slice(0, i));
      if (i >= cmd.length) {
        clearInterval(interval);
        setTimeout(() => setShowOutput(true), 200);
      }
    }, 30);
    return () => clearInterval(interval);
  }, [activeTab]);

  useEffect(() => {
    const cleanup = animateCommand();
    return cleanup;
  }, [animateCommand]);

  useEffect(() => {
    const timer = setInterval(() => {
      setActiveTab((prev) => (prev + 1) % demos.length);
    }, 6000);
    return () => clearInterval(timer);
  }, []);

  const tabNames = ["check", "audit", "strip", "export"];

  return (
    <div className="w-full max-w-3xl mx-auto">
      <div className="flex gap-1 mb-0">
        {tabNames.map((name, i) => (
          <button
            key={name}
            onClick={() => setActiveTab(i)}
            className={`px-4 py-2 text-sm font-mono rounded-t-lg transition-colors ${
              i === activeTab
                ? "bg-[#1a1a2e] text-emerald-400 border-t border-x border-emerald-400/30"
                : "bg-[#111] text-gray-500 hover:text-gray-300"
            }`}
          >
            {name}
          </button>
        ))}
      </div>

      <div className="bg-[#1a1a2e] rounded-b-xl rounded-tr-xl border border-emerald-400/10 overflow-hidden">
        <div className="flex items-center gap-2 px-4 py-3 bg-[#12121f] border-b border-white/5">
          <div className="w-3 h-3 rounded-full bg-red-500/70" />
          <div className="w-3 h-3 rounded-full bg-yellow-500/70" />
          <div className="w-3 h-3 rounded-full bg-green-500/70" />
          <span className="ml-2 text-xs text-gray-500 font-mono">
            ~/project
          </span>
        </div>

        <div className="p-4 font-mono text-sm min-h-[280px]">
          <div className="flex">
            <span className="text-emerald-400">$</span>
            <span className="ml-2">{typedCommand}</span>
            {!showOutput && (
              <span className="ml-0.5 w-2 h-5 bg-emerald-400 inline-block animate-pulse" />
            )}
          </div>

          {showOutput && (
            <div className="mt-3 space-y-0.5 animate-[fadeInUp_0.3s_ease-out]">
              {demos[activeTab].output.map((line, i) => (
                <div
                  key={i}
                  className={line.color || "text-gray-300"}
                >
                  {line.text || " "}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
