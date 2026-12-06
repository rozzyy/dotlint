"use client";

import { useState } from "react";

const methods = [
  { name: "cargo", command: "cargo install dotlint" },
  {
    name: "binary",
    command:
      'curl -fsSL https://github.com/rozzyy/dotlint/releases/latest/download/dotlint-$(uname -s)-$(uname -m) -o dotlint && chmod +x dotlint',
  },
];

export default function Install() {
  const [active, setActive] = useState(0);
  const [copied, setCopied] = useState(false);

  const copy = () => {
    navigator.clipboard.writeText(methods[active].command);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <section className="py-24 px-6" id="install">
      <div className="max-w-2xl mx-auto text-center">
        <h2 className="text-3xl font-bold mb-4">Get started in seconds</h2>
        <p className="text-gray-400 mb-8">
          Single binary, no runtime, no dependencies.
        </p>

        <div className="flex justify-center gap-2 mb-4">
          {methods.map((m, i) => (
            <button
              key={m.name}
              onClick={() => setActive(i)}
              className={`px-4 py-2 text-sm font-mono rounded-lg transition-colors ${
                i === active
                  ? "bg-emerald-400/10 text-emerald-400 border border-emerald-400/30"
                  : "text-gray-500 hover:text-gray-300"
              }`}
            >
              {m.name}
            </button>
          ))}
        </div>

        <div className="relative group">
          <div className="bg-[#1a1a2e] rounded-xl border border-emerald-400/10 p-4 font-mono text-sm text-left">
            <span className="text-emerald-400">$</span>{" "}
            <span className="text-gray-200">{methods[active].command}</span>
          </div>
          <button
            onClick={copy}
            className="absolute top-3 right-3 px-3 py-1.5 text-xs rounded-md bg-white/5 hover:bg-white/10 text-gray-400 hover:text-white transition-colors"
          >
            {copied ? "Copied!" : "Copy"}
          </button>
        </div>

        <div className="flex justify-center gap-4 mt-8 text-xs text-gray-500 font-mono">
          <span className="px-2 py-1 rounded bg-white/5">MIT License</span>
          <span className="px-2 py-1 rounded bg-white/5">~2MB binary</span>
          <span className="px-2 py-1 rounded bg-white/5">&lt;5ms startup</span>
        </div>
      </div>
    </section>
  );
}
