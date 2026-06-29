function App() {
  return (
    <main className="min-h-screen bg-[radial-gradient(circle_at_top,_rgba(36,60,92,0.2),_transparent_42%),linear-gradient(180deg,_#08111d_0%,_#101b2b_48%,_#f2efe6_48%,_#f6f3eb_100%)] text-slate-100">
      <div className="mx-auto flex min-h-screen max-w-7xl flex-col gap-6 px-6 py-8 lg:px-8">
        <header className="flex items-center justify-between rounded-2xl border border-white/10 bg-slate-950/55 px-5 py-4 shadow-[0_20px_60px_rgba(0,0,0,0.25)] backdrop-blur">
          <div>
            <p className="text-xs uppercase tracking-[0.3em] text-cyan-200/70">
              Local-first desktop
            </p>
            <h1 className="mt-2 text-2xl font-semibold text-white">
              Personal Video Knowledge Library
            </h1>
          </div>
          <div className="rounded-full border border-emerald-400/30 bg-emerald-400/10 px-3 py-1 text-sm text-emerald-200">
            Tailwind ready
          </div>
        </header>

        <section className="grid flex-1 gap-6 lg:grid-cols-[240px_minmax(0,1fr)]">
          <aside className="rounded-2xl border border-white/10 bg-slate-950/60 p-4 shadow-[0_20px_60px_rgba(0,0,0,0.2)] backdrop-blur">
            <p className="text-xs uppercase tracking-[0.3em] text-slate-400">
              Workspace
            </p>
            <nav className="mt-4 space-y-2">
              <a className="block rounded-xl bg-cyan-400/15 px-3 py-2 text-sm font-medium text-cyan-100">
                Library
              </a>
              <a className="block rounded-xl px-3 py-2 text-sm text-slate-300 transition hover:bg-white/5">
                Processing Queue
              </a>
              <a className="block rounded-xl px-3 py-2 text-sm text-slate-300 transition hover:bg-white/5">
                Transcript Review
              </a>
              <a className="block rounded-xl px-3 py-2 text-sm text-slate-300 transition hover:bg-white/5">
                Search
              </a>
              <a className="block rounded-xl px-3 py-2 text-sm text-slate-300 transition hover:bg-white/5">
                Settings
              </a>
            </nav>
          </aside>

          <section className="grid gap-6">
            <div className="grid gap-4 md:grid-cols-3">
              <article className="rounded-2xl border border-white/10 bg-slate-950/60 p-5 shadow-[0_18px_48px_rgba(0,0,0,0.2)]">
                <p className="text-sm text-slate-400">Videos in library</p>
                <p className="mt-3 text-4xl font-semibold text-white">0</p>
              </article>
              <article className="rounded-2xl border border-white/10 bg-slate-950/60 p-5 shadow-[0_18px_48px_rgba(0,0,0,0.2)]">
                <p className="text-sm text-slate-400">Waiting review</p>
                <p className="mt-3 text-4xl font-semibold text-white">0</p>
              </article>
              <article className="rounded-2xl border border-white/10 bg-slate-950/60 p-5 shadow-[0_18px_48px_rgba(0,0,0,0.2)]">
                <p className="text-sm text-slate-400">Approved for AI</p>
                <p className="mt-3 text-4xl font-semibold text-white">0</p>
              </article>
            </div>

            <article className="grid gap-6 rounded-[28px] bg-white px-6 py-8 text-slate-900 shadow-[0_24px_80px_rgba(8,17,29,0.18)] lg:grid-cols-[minmax(0,1fr)_280px]">
              <div>
                <p className="text-sm font-medium uppercase tracking-[0.28em] text-cyan-700">
                  First screen
                </p>
                <h2 className="mt-3 text-3xl font-semibold tracking-tight text-slate-950">
                  Import your first long-form video and keep everything local.
                </h2>
                <p className="mt-4 max-w-2xl text-base leading-7 text-slate-600">
                  This scaffold is ready for the desktop shell, typed React
                  UI, and Tailwind styling. Later tasks will attach SQLite,
                  queue processing, transcript review, and AI summaries.
                </p>
                <div className="mt-8 flex flex-wrap gap-3">
                  <button className="rounded-full bg-slate-950 px-5 py-3 text-sm font-medium text-white transition hover:bg-slate-800">
                    Import video
                  </button>
                  <button className="rounded-full border border-slate-300 px-5 py-3 text-sm font-medium text-slate-700 transition hover:border-slate-400 hover:bg-slate-50">
                    Open settings
                  </button>
                </div>
              </div>

              <div className="rounded-2xl border border-slate-200 bg-slate-50 p-4">
                <p className="text-xs font-medium uppercase tracking-[0.24em] text-slate-500">
                  MVP pillars
                </p>
                <div className="mt-4 space-y-3">
                  {[
                    "Import local files without uploading media",
                    "Review transcripts before any cloud call",
                    "Search summaries, notes, tags, and transcript text",
                  ].map((item) => (
                    <div
                      key={item}
                      className="rounded-2xl border border-slate-200 bg-white px-4 py-3 text-sm text-slate-700"
                    >
                      {item}
                    </div>
                  ))}
                </div>
              </div>
            </article>
          </section>
        </section>
      </div>
    </main>
  );
}

export default App;
