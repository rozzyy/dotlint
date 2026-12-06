import TerminalDemo from "./TerminalDemo";

export default function Hero() {
  return (
    <section className="pt-24 pb-16 px-6">
      <div className="max-w-4xl mx-auto text-center">
        <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-emerald-400/20 bg-emerald-400/5 text-emerald-400 text-sm font-mono mb-8">
          <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
          Built with Rust
        </div>

        <h1 className="text-5xl sm:text-6xl font-bold tracking-tight mb-6">
          Stop pushing broken{" "}
          <span className="bg-gradient-to-r from-emerald-400 to-cyan-400 bg-clip-text text-transparent">
            .env
          </span>{" "}
          files
        </h1>

        <p className="text-xl text-gray-400 max-w-2xl mx-auto mb-12">
          A fast, opinionated .env linter built in Rust. Catch mistakes before
          they break production.
        </p>

        <div className="flex justify-center gap-4 mb-16">
          <a
            href="#install"
            className="px-6 py-3 rounded-lg bg-gradient-to-r from-emerald-500 to-cyan-500 text-black font-semibold hover:opacity-90 transition-opacity"
          >
            Install
          </a>
          <a
            href="https://github.com/user/envdoctor"
            className="px-6 py-3 rounded-lg border border-gray-700 text-gray-300 hover:border-gray-500 hover:text-white transition-colors"
          >
            GitHub
          </a>
        </div>

        <TerminalDemo />
      </div>
    </section>
  );
}
