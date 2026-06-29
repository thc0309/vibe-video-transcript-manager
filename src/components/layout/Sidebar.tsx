import { appRoutes, type AppRouteId } from "../../app/routes";

interface SidebarProps {
  activeRouteId: AppRouteId;
  onRouteChange: (routeId: AppRouteId) => void;
}

const routeSections = ["Workflows", "Library", "System"] as const;

export function Sidebar({ activeRouteId, onRouteChange }: SidebarProps) {
  return (
    <aside className="border-b border-slate-200 bg-slate-950 text-slate-100 lg:border-b-0 lg:border-r">
      <div className="flex h-full flex-col gap-4 p-4">
        <div className="rounded-lg border border-white/10 bg-white/5 p-4">
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-cyan-200">
            Local Library
          </p>
          <h1 className="mt-2 text-lg font-semibold leading-6 text-white">
            Video Knowledge Manager
          </h1>
          <p className="mt-2 text-sm leading-5 text-slate-400">
            Private video transcripts, summaries, notes, and exports.
          </p>
        </div>

        <nav
          aria-label="Primary navigation"
          className="flex gap-3 overflow-x-auto pb-1 lg:block lg:space-y-5 lg:overflow-visible lg:pb-0"
        >
          {routeSections.map((section) => (
            <div key={section} className="min-w-52 lg:min-w-0">
              <p className="mb-2 px-2 text-xs font-medium uppercase tracking-[0.16em] text-slate-500">
                {section}
              </p>
              <div className="space-y-1">
                {appRoutes
                  .filter((route) => route.section === section)
                  .map((route) => {
                    const isActive = route.id === activeRouteId;

                    return (
                      <button
                        key={route.id}
                        type="button"
                        aria-current={isActive ? "page" : undefined}
                        className={`w-full rounded-md px-3 py-2 text-left text-sm transition ${
                          isActive
                            ? "bg-cyan-300 text-slate-950"
                            : "text-slate-300 hover:bg-white/8 hover:text-white"
                        }`}
                        onClick={() => onRouteChange(route.id)}
                      >
                        {route.label}
                      </button>
                    );
                  })}
              </div>
            </div>
          ))}
        </nav>
      </div>
    </aside>
  );
}
