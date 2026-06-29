import type { AppRoute } from "../../app/routes";

interface TopBarProps {
  activeRoute: AppRoute;
}

export function TopBar({ activeRoute }: TopBarProps) {
  return (
    <header className="border-b border-slate-200 bg-white">
      <div className="flex flex-col gap-3 px-4 py-4 sm:px-5 lg:flex-row lg:items-center lg:justify-between lg:px-6">
        <div>
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-cyan-700">
            {activeRoute.eyebrow}
          </p>
          <h2 className="mt-1 text-2xl font-semibold tracking-tight text-slate-950">
            {activeRoute.title}
          </h2>
        </div>
        <div className="grid grid-cols-3 gap-2 text-sm">
          {activeRoute.metrics.map((metric) => (
            <div
              key={metric.label}
              className="rounded-md border border-slate-200 bg-slate-50 px-3 py-2"
            >
              <p className="text-xs text-slate-500">{metric.label}</p>
              <p className="mt-1 font-semibold text-slate-900">
                {metric.value}
              </p>
            </div>
          ))}
        </div>
      </div>
    </header>
  );
}
