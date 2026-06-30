import { getAppRoutes, getRouteSections, type AppRouteId } from "../../app/routes";
import type { AppLanguage } from "../../lib/tauri";

interface SidebarProps {
  activeRouteId: AppRouteId;
  language?: AppLanguage;
  onRouteChange: (routeId: AppRouteId) => void;
}

export function Sidebar({
  activeRouteId,
  language = "english",
  onRouteChange,
}: SidebarProps) {
  const appRoutes = getAppRoutes(language);
  const routeSections = getRouteSections(language);

  return (
    <aside className="border-b border-slate-200 bg-slate-950 text-slate-100 lg:border-b-0 lg:border-r">
      <div className="flex h-full flex-col gap-4 p-4">
        <div className="rounded-lg border border-white/10 bg-white/5 p-4">
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-cyan-200">
            {language === "vietnamese" ? "Thư viện cục bộ" : "Local Library"}
          </p>
          <h1 className="mt-2 text-lg font-semibold leading-6 text-white">
            Video Knowledge Manager
          </h1>
          <p className="mt-2 text-sm leading-5 text-slate-400">
            {language === "vietnamese"
              ? "Transcript, tóm tắt, ghi chú và export video riêng tư."
              : "Private video transcripts, summaries, notes, and exports."}
          </p>
        </div>

        <nav
          aria-label="Primary navigation"
          className="flex gap-3 overflow-x-auto pb-1 lg:block lg:space-y-5 lg:overflow-visible lg:pb-0"
        >
          {routeSections.map((section) => (
            <div key={section.id} className="min-w-52 lg:min-w-0">
              <p className="mb-2 px-2 text-xs font-medium uppercase tracking-[0.16em] text-slate-500">
                {section.label}
              </p>
              <div className="space-y-1">
                {appRoutes
                  .filter((route) => route.section === section.id && route.id !== "detail")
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
