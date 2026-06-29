import { useState } from "react";

import { Sidebar } from "../components/layout/Sidebar";
import { TopBar } from "../components/layout/TopBar";
import { Dashboard } from "../features/dashboard/Dashboard";
import { ImportScreen } from "../features/import/ImportScreen";
import { LibraryScreen } from "../features/library/LibraryScreen";
import { PlaceholderScreen } from "../features/placeholders/PlaceholderScreen";
import { QueueScreen } from "../features/queue/QueueScreen";
import { SettingsScreen } from "../features/settings/SettingsScreen";
import { type AppRouteId, getRouteById } from "./routes";

export function AppShell() {
  const [activeRouteId, setActiveRouteId] = useState<AppRouteId>("dashboard");
  const activeRoute = getRouteById(activeRouteId);

  return (
    <div className="min-h-screen bg-stone-100 text-slate-950">
      <div className="grid min-h-screen grid-cols-1 lg:grid-cols-[272px_minmax(0,1fr)]">
        <Sidebar
          activeRouteId={activeRouteId}
          onRouteChange={setActiveRouteId}
        />
        <div className="flex min-w-0 flex-col">
          <TopBar activeRoute={activeRoute} />
          <main className="min-w-0 flex-1 px-4 py-4 sm:px-5 lg:px-6">
            {activeRouteId === "dashboard" && (
              <Dashboard onRouteChange={setActiveRouteId} />
            )}
            {activeRouteId === "import" && <ImportScreen />}
            {activeRouteId === "library" && <LibraryScreen />}
            {activeRouteId === "queue" && <QueueScreen />}
            {activeRouteId === "settings" && <SettingsScreen />}
            {!["dashboard", "import", "library", "queue", "settings"].includes(
              activeRouteId,
            ) && <PlaceholderScreen route={activeRoute} />}
          </main>
        </div>
      </div>
    </div>
  );
}
