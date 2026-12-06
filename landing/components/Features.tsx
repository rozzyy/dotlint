const features = [
  {
    icon: "🔍",
    title: "Check",
    description:
      "Validate format, detect duplicates, catch typos, verify URLs and ports.",
    example: "envdoctor check .env --strict",
  },
  {
    icon: "⚖️",
    title: "Diff",
    description:
      "Compare two .env files side-by-side. See what changed at a glance.",
    example: "envdoctor diff .env .env.prod",
  },
  {
    icon: "🔗",
    title: "Sync",
    description:
      "Ensure your .env matches the template. Find missing and extra keys.",
    example: "envdoctor sync .env.example .env",
  },
  {
    icon: "🔒",
    title: "Audit",
    description:
      "Detect exposed secrets, weak passwords, and keys that shouldn't be committed.",
    example: "envdoctor audit .env",
  },
];

export default function Features() {
  return (
    <section className="py-24 px-6" id="features">
      <div className="max-w-5xl mx-auto">
        <h2 className="text-3xl font-bold text-center mb-4">
          Four commands. Zero config.
        </h2>
        <p className="text-gray-400 text-center mb-16 max-w-xl mx-auto">
          Everything you need to keep .env files healthy. Works out of the box.
        </p>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-6">
          {features.map((f) => (
            <div
              key={f.title}
              className="group p-6 rounded-xl border border-gray-800 bg-[#111]/50 hover:border-emerald-400/30 hover:bg-emerald-400/[0.02] transition-all"
            >
              <div className="text-3xl mb-4">{f.icon}</div>
              <h3 className="text-xl font-semibold mb-2">{f.title}</h3>
              <p className="text-gray-400 text-sm mb-4">{f.description}</p>
              <code className="text-xs text-emerald-400/70 font-mono bg-emerald-400/5 px-2 py-1 rounded">
                $ {f.example}
              </code>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
