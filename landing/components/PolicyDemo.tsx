export default function PolicyDemo() {
  return (
    <section className="py-24 px-6 bg-[#0d0d1a]">
      <div className="max-w-4xl mx-auto">
        <h2 className="text-3xl font-bold text-center mb-4">
          Inline policy annotations
        </h2>
        <p className="text-gray-400 text-center mb-12 max-w-xl mx-auto">
          Add validation rules as comments directly in your .env file. No config files, no schemas — just comments.
        </p>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div>
            <div className="text-sm font-mono text-gray-500 mb-2">
              .env
            </div>
            <div className="bg-[#1a1a2e] rounded-xl border border-emerald-400/10 p-5 font-mono text-sm space-y-1">
              <div className="text-gray-500"># dotlint:required,url</div>
              <div>
                <span className="text-cyan-400">DATABASE_URL</span>
                <span className="text-gray-500">=</span>
                <span className="text-green-400">postgres://localhost/db</span>
              </div>
              <div className="h-2" />
              <div className="text-gray-500"># dotlint:required,min=8</div>
              <div>
                <span className="text-cyan-400">SESSION_SECRET</span>
                <span className="text-gray-500">=</span>
                <span className="text-red-400">short</span>
              </div>
              <div className="h-2" />
              <div className="text-gray-500"># dotlint:boolean</div>
              <div>
                <span className="text-cyan-400">DEBUG</span>
                <span className="text-gray-500">=</span>
                <span className="text-red-400">maybe</span>
              </div>
              <div className="h-2" />
              <div className="text-gray-500"># dotlint:port</div>
              <div>
                <span className="text-cyan-400">APP_PORT</span>
                <span className="text-gray-500">=</span>
                <span className="text-green-400">3000</span>
              </div>
            </div>
          </div>

          <div>
            <div className="text-sm font-mono text-gray-500 mb-2">
              $ dotlint check .env
            </div>
            <div className="bg-[#1a1a2e] rounded-xl border border-red-400/10 p-5 font-mono text-sm space-y-1">
              <div className="text-green-400">✓ 4 variables loaded</div>
              <div className="text-red-400">
                ✗ LINE 5: SESSION_SECRET must be at least 8 characters (policy: min=8)
              </div>
              <div className="text-red-400">
                ✗ LINE 8: DEBUG must be a boolean (policy: boolean)
              </div>
              <div className="h-2" />
              <div className="text-gray-300">Result: 2 errors, 0 warnings</div>
            </div>

            <div className="mt-6 space-y-3">
              <div className="flex items-start gap-3">
                <span className="text-emerald-400 text-lg">→</span>
                <div>
                  <div className="text-sm font-semibold">Zero config</div>
                  <div className="text-xs text-gray-500">Rules live in the file they validate</div>
                </div>
              </div>
              <div className="flex items-start gap-3">
                <span className="text-emerald-400 text-lg">→</span>
                <div>
                  <div className="text-sm font-semibold">7 policy types</div>
                  <div className="text-xs text-gray-500">required, url, port, number, boolean, min=N, pattern=REGEX</div>
                </div>
              </div>
              <div className="flex items-start gap-3">
                <span className="text-emerald-400 text-lg">→</span>
                <div>
                  <div className="text-sm font-semibold">CI-ready</div>
                  <div className="text-xs text-gray-500">Exit code 2 on policy violations, JSON output for automation</div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
