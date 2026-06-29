import type { AppRoute } from "../../app/routes";

interface PlaceholderScreenProps {
  route: AppRoute;
}

export function PlaceholderScreen({ route }: PlaceholderScreenProps) {
  return (
    <section className="rounded-lg border border-slate-200 bg-white p-4">
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
        <div>
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-cyan-700">
            {route.eyebrow}
          </p>
          <h3 className="mt-2 text-xl font-semibold text-slate-950">
            {route.title}
          </h3>
          <p className="mt-3 max-w-3xl text-sm leading-6 text-slate-600">
            {route.description}
          </p>
          <button
            type="button"
            className="mt-5 rounded-md bg-slate-950 px-3 py-2 text-sm font-medium text-white hover:bg-slate-800"
          >
            {route.primaryAction}
          </button>
        </div>

        <div className="rounded-lg border border-slate-200 bg-slate-50 p-3">
          <h4 className="text-sm font-semibold text-slate-900">
            Placeholder state
          </h4>
          <dl className="mt-3 grid gap-2">
            {route.metrics.map((metric) => (
              <div
                key={metric.label}
                className="flex items-center justify-between rounded-md bg-white px-3 py-2 text-sm"
              >
                <dt className="text-slate-500">{metric.label}</dt>
                <dd className="font-medium text-slate-900">{metric.value}</dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  );
}
