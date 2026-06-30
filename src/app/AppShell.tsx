import { useEffect, useState } from "react";

import { Sidebar } from "../components/layout/Sidebar";
import { TopBar } from "../components/layout/TopBar";
import { Dashboard } from "../features/dashboard/Dashboard";
import { CategoriesScreen } from "../features/categories/CategoriesScreen";
import { ImportScreen } from "../features/import/ImportScreen";
import { LibraryScreen } from "../features/library/LibraryScreen";
import { PlaceholderScreen } from "../features/placeholders/PlaceholderScreen";
import { QueueScreen } from "../features/queue/QueueScreen";
import { SearchScreen } from "../features/search/SearchScreen";
import { SettingsScreen } from "../features/settings/SettingsScreen";
import { TranscriptReviewScreen } from "../features/transcript-review/TranscriptReviewScreen";
import { VideoDetailScreen } from "../features/video-detail/VideoDetailScreen";
import { loadAppSettings, type AppLanguage } from "../lib/tauri";
import { type AppRouteId, getRouteById } from "./routes";

export function AppShell() {
  const [activeRouteId, setActiveRouteId] = useState<AppRouteId>("dashboard");
  const [language, setLanguage] = useState<AppLanguage>("english");
  const [selectedVideoId, setSelectedVideoId] = useState<string | null>(null);
  const [playerTimestamp, setPlayerTimestamp] = useState<number | null>(null);
  const activeRoute = getRouteById(activeRouteId, language);

  useEffect(() => {
    let isCurrent = true;

    void loadAppSettings()
      .then((settings) => {
        if (isCurrent) {
          setLanguage(settings.appLanguage);
        }
      })
      .catch(() => {
        if (isCurrent) {
          setLanguage("english");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, []);

  function openDetail(videoId: string, timestampSeconds?: number | null) {
    setSelectedVideoId(videoId);
    setPlayerTimestamp(timestampSeconds ?? null);
    setActiveRouteId("detail");
  }

  function openReview(videoId: string, timestampSeconds?: number | null) {
    setSelectedVideoId(videoId);
    setPlayerTimestamp(timestampSeconds ?? null);
    setActiveRouteId("review");
  }

  return (
    <div className="min-h-screen bg-stone-100 text-slate-950">
      <div className="grid min-h-screen grid-cols-1 lg:grid-cols-[272px_minmax(0,1fr)]">
        <Sidebar
          activeRouteId={activeRouteId}
          language={language}
          onRouteChange={setActiveRouteId}
        />
        <div className="flex min-w-0 flex-col">
          <TopBar activeRoute={activeRoute} />
          <main className="min-w-0 flex-1 px-4 py-4 sm:px-5 lg:px-6">
            {activeRouteId === "dashboard" && (
              <Dashboard
                language={language}
                onOpenDetail={openDetail}
                onRouteChange={setActiveRouteId}
              />
            )}
            {activeRouteId === "import" && <ImportScreen language={language} />}
            {activeRouteId === "library" && (
              <LibraryScreen
                language={language}
                onOpenDetail={openDetail}
                onOpenReview={openReview}
              />
            )}
            {activeRouteId === "queue" && <QueueScreen language={language} />}
            {activeRouteId === "search" && (
              <SearchScreen
                language={language}
                onOpenResult={(videoId, timestampSeconds) =>
                  openDetail(videoId, timestampSeconds)
                }
              />
            )}
            {activeRouteId === "categories" && <CategoriesScreen language={language} />}
            {activeRouteId === "review" && (
              <TranscriptReviewScreen
                initialSeekSeconds={playerTimestamp}
                key={selectedVideoId ?? "review-empty"}
                language={language}
                onOpenDetail={openDetail}
                videoId={selectedVideoId}
              />
            )}
            {activeRouteId === "detail" && (
              <VideoDetailScreen
                initialSeekSeconds={playerTimestamp}
                key={selectedVideoId ?? "detail-empty"}
                language={language}
                videoId={selectedVideoId}
              />
            )}
            {activeRouteId === "settings" && (
              <SettingsScreen
                language={language}
                onLanguageChange={setLanguage}
              />
            )}
            {!["dashboard", "import", "library", "queue", "settings", "search", "categories", "review", "detail"].includes(
              activeRouteId,
            ) && <PlaceholderScreen route={activeRoute} />}
          </main>
        </div>
      </div>
    </div>
  );
}
