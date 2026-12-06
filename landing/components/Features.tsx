const features = [
  {
    icon: "🔍",
    title: "Check + Policy",
    description:
      "Validate format, detect duplicates, catch typos — with inline policy annotations for per-key rules.",
    example: "dotlint check .env --strict",
  },
  {
    icon: "🔒",
    title: "Audit",
    description:
      "Detect secrets via regex + Shannon entropy analysis. Flag weak passwords and missing .gitignore.",
    example: "dotlint audit .env",
  },
  {
    icon: "📋",
    title: "Strip",
    description:
      "Generate safe .env.example by stripping values. Preserves comments and structure for commits.",
    example: "dotlint strip .env -o .env.example",
  },
  {
    icon: "📦",
    title: "Export",
    description:
      "Convert .env to Docker Compose, Kubernetes ConfigMap, or shell exports — with auto-masked secrets.",
    example: "dotlint export .env k8s",
  },
  {
    icon: "⚖️",
    title: "Diff",
    description:
      "Compare two .env files side-by-side. See added, removed, and changed keys at a glance.",
    example: "dotlint diff .env .env.prod",
  },
  {
    icon: "🔗",
    title: "Sync",
    description:
      "Ensure your .env matches the template. Find missing and extra keys before deployment.",
    example: "dotlint sync .env.example .env",
  },
];

export default function Features() {
  return (
    <section className="py-24 px-6" id="features">
      <div className="max-w-5xl mx-auto">
        <h2 className="text-3xl font-bold text-center mb-4">
          Six commands. Zero config.
        </h2>
        <p className="text-gray-400 text-center mb-16 max-w-xl mx-auto">
          Security scanning, policy enforcement, and DevOps export — built in from day one.
        </p>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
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
