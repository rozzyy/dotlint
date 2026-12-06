export default function Footer() {
  return (
    <footer className="py-12 px-6 border-t border-gray-800/50">
      <div className="max-w-4xl mx-auto flex flex-col sm:flex-row justify-between items-center gap-4">
        <div className="font-mono text-sm text-gray-500">
          <span className="text-emerald-400 font-semibold">envdoctor</span>{" "}
          &middot; Built with Rust
        </div>

        <div className="flex gap-6 text-sm text-gray-500">
          <a
            href="https://github.com/user/envdoctor"
            className="hover:text-white transition-colors"
          >
            GitHub
          </a>
          <a
            href="https://crates.io/crates/envdoctor"
            className="hover:text-white transition-colors"
          >
            crates.io
          </a>
        </div>
      </div>
    </footer>
  );
}
