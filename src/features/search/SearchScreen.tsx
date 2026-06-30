import { useState } from "react";

import {
  searchLibrary,
  tauriErrorMessage,
  type AppLanguage,
  type SearchResult,
} from "../../lib/tauri";

export interface SearchApi {
  searchLibrary: (query: string) => Promise<SearchResult[]>;
}

interface SearchScreenProps {
  api?: SearchApi;
  language?: AppLanguage;
  onOpenResult?: (videoId: string, timestampSeconds?: number | null) => void;
}

const defaultApi: SearchApi = { searchLibrary };

export function SearchScreen({
  api = defaultApi,
  language = "english",
  onOpenResult,
}: SearchScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<SearchResult[]>([]);
  const [status, setStatus] = useState(
    isVietnamese ? "Nhập từ khóa để tìm" : "Enter a query to search",
  );

  async function handleSearch() {
    setStatus(isVietnamese ? "Đang tìm kiếm" : "Searching");
    try {
      const nextResults = await api.searchLibrary(query);
      setResults(nextResults);
      setStatus(
        nextResults.length > 0
          ? isVietnamese
            ? "Đã có kết quả"
            : "Results loaded"
          : isVietnamese
            ? "Không có kết quả"
            : "No results",
      );
    } catch (error) {
      setStatus(tauriErrorMessage(error, "Search failed"));
    }
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Truy xuất" : "Retrieval"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {isVietnamese ? "Tìm kiếm" : "Search"}
          </h3>
        </div>
        <p className="text-sm font-semibold text-slate-700" role="status">
          {status}
        </p>
      </div>
      <div className="flex gap-3 rounded-md border border-stone-300 bg-white p-4 shadow-sm">
        <input
          aria-label="Search query"
          className="h-11 flex-1 rounded-md border border-stone-300 px-3 text-sm text-slate-900 outline-none focus:border-emerald-600"
          onChange={(event) => setQuery(event.target.value)}
          placeholder={isVietnamese ? "Transcript, summary, notes" : "Transcript, summary, notes"}
          value={query}
        />
        <button
          className="h-11 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white"
          onClick={() => void handleSearch()}
          type="button"
        >
          {isVietnamese ? "Tìm" : "Search"}
        </button>
      </div>
      <div className="grid gap-3">
        {results.map((result) => (
          <article
            className="rounded-md border border-stone-300 bg-white p-4 shadow-sm"
            key={`${result.videoId}-${result.matchKind}-${result.timestampSeconds ?? "none"}`}
          >
            <div className="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between">
              <div>
                <p className="text-base font-semibold text-slate-950">{result.title}</p>
                <p className="mt-1 text-sm text-slate-500">{result.matchKind}</p>
                <p className="mt-3 text-sm text-slate-700">{result.snippet}</p>
              </div>
              <button
                className="h-10 rounded-md border border-stone-300 bg-white px-4 text-sm font-semibold text-slate-900"
                onClick={() => onOpenResult?.(result.videoId, result.timestampSeconds)}
                type="button"
              >
                {result.timestampSeconds != null
                  ? `${isVietnamese ? "Mở tại" : "Open at"} ${formatTimestamp(result.timestampSeconds)}`
                  : isVietnamese
                    ? "Mở video"
                    : "Open video"}
              </button>
            </div>
          </article>
        ))}
      </div>
    </section>
  );
}

function formatTimestamp(seconds: number) {
  const total = Math.floor(seconds);
  const minutes = Math.floor(total / 60)
    .toString()
    .padStart(2, "0");
  const remaining = Math.floor(total % 60)
    .toString()
    .padStart(2, "0");
  return `${minutes}:${remaining}`;
}
