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
    command: "envdoctor check .env --strict",
    output: [
      { text: "✓ 24 variables loaded", color: "text-green-400" },
      { text: "⚠ LINE 7: DB_HOST has empty value", color: "text-yellow-400" },
      {
        text: "✗ LINE 12: Duplicate key DATABASE_URL (first seen line 3)",
        color: "text-red-400",
      },
      {
        text: "✗ LINE 15: Invalid format — missing '='",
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
    command: "envdoctor diff .env .env.production",
    output: [
      {
        text: "+ API_KEY                       sk-prod-xxx...",
        color: "text-green-400",
      },
      {
        text: "- DEBUG=true                    (missing)",
        color: "text-red-400",
      },
      {
        text: "~ DATABASE_URL                  localhost → rds.amazonaws.com",
        color: "text-yellow-400",
      },
      {
        text: "~ PORT                          3000 → 8080",
        color: "text-yellow-400",
      },
      { text: "" },
      { text: "Summary: 1 added, 1 removed, 2 changed, 21 unchanged" },
    ],
  },
  {
    command: "envdoctor sync .env.example .env",
    output: [
      { text: "Missing in .env (defined in .env.example):" },
      { text: "  ✗ REDIS_URL", color: "text-red-400" },
      { text: "  ✗ SMTP_HOST", color: "text-red-400" },
      { text: "  ✗ SMTP_PORT", color: "text-red-400" },
      { text: "" },
      { text: "Missing: 3 | Extra: 2" },
    ],
  },
  {
    command: "envdoctor audit .env",
    output: [
      { text: "🔒 Security Audit", color: "text-white font-bold" },
      {
        text: "✗ LINE 5: AWS_SECRET_ACCESS_KEY contains what looks like an AWS secret",
        color: "text-red-400",
      },
      {
        text: "✗ LINE 9: PRIVATE_KEY contains a PEM-formatted key",
        color: "text-red-400",
      },
      {
        text: "⚠ LINE 14: DB_PASSWORD value is less than 8 characters",
        color: "text-yellow-400",
      },
      { text: "" },
      {
        text: "Risk: HIGH — 2 secrets detected, 1 weak credential",
        color: "text-red-400 font-bold",
      },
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

  const tabNames = ["check", "diff", "sync", "audit"];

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
                  {line.text || " "}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
