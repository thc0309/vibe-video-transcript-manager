import type { AppRouteId } from "../../app/routes";
import { useEffect, useState } from "react";

import {
  listRecentVideoNotes,
  type AppLanguage,
  type VideoNote,
} from "../../lib/tauri";

interface DashboardProps {
  language?: AppLanguage;
  onRouteChange: (routeId: AppRouteId) => void;
  onOpenDetail?: (videoId: string) => void;
}

const englishQueueRows = [
  {
    file: "No active jobs",
    step: "Queue is idle",
    status: "Ready",
  },
  {
    file: "Transcript review",
    step: "Waiting for imported videos",
    status: "Blocked",
  },
  {
    file: "AI summary",
    step: "Requires approved transcript",
    status: "Gated",
  },
];

const vietnameseQueueRows = [
  {
    file: "Không có job đang chạy",
    step: "Hàng đợi đang rảnh",
    status: "Sẵn sàng",
  },
  {
    file: "Review transcript",
    step: "Đang chờ video đã xử lý",
    status: "Bị chặn",
  },
  {
    file: "AI summary",
    step: "Cần transcript đã duyệt",
    status: "Có điều kiện",
  },
];

const categoryRows = [
  "Education",
  "Research",
  "Tutorial",
  "Meeting",
  "Personal",
  "Other",
];

export function Dashboard({
  language = "english",
  onRouteChange,
  onOpenDetail,
}: DashboardProps) {
  const isVietnamese = language === "vietnamese";
  const queueRows = isVietnamese ? vietnameseQueueRows : englishQueueRows;
  const [recentNotes, setRecentNotes] = useState<VideoNote[]>([]);

  useEffect(() => {
    let isCurrent = true;
    void listRecentVideoNotes()
      .then((notes) => {
        if (isCurrent) {
          setRecentNotes(notes);
        }
      })
      .catch(() => {
        if (isCurrent) {
          setRecentNotes([]);
        }
      });

    return () => {
      isCurrent = false;
    };
  }, []);

  return (
    <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_360px]">
      <section className="rounded-lg border border-slate-200 bg-white p-4">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <h3 className="text-lg font-semibold text-slate-950">
              {isVietnamese ? "Hàng đợi công việc" : "Work queue"}
            </h3>
            <p className="mt-1 text-sm text-slate-600">
              {isVietnamese
                ? "Trạng thái xử lý sẽ hiển thị tại đây khi có video được import."
                : "Processing visibility starts here once imports are available."}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              className="rounded-md bg-slate-950 px-3 py-2 text-sm font-medium text-white hover:bg-slate-800"
              onClick={() => onRouteChange("import")}
            >
              {isVietnamese ? "Import video" : "Import video"}
            </button>
            <button
              type="button"
              className="rounded-md border border-slate-300 px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
              onClick={() => onRouteChange("search")}
            >
              {isVietnamese ? "Tìm kiếm" : "Search"}
            </button>
          </div>
        </div>

        <div className="mt-4 overflow-hidden rounded-lg border border-slate-200">
          <table className="w-full min-w-[640px] border-collapse text-left text-sm">
            <thead className="bg-slate-50 text-xs uppercase tracking-[0.12em] text-slate-500">
              <tr>
                <th className="px-4 py-3 font-medium">
                  {isVietnamese ? "Mục" : "Item"}
                </th>
                <th className="px-4 py-3 font-medium">
                  {isVietnamese ? "Bước hiện tại" : "Current step"}
                </th>
                <th className="px-4 py-3 font-medium">
                  {isVietnamese ? "Trạng thái" : "Status"}
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-200">
              {queueRows.map((row) => (
                <tr key={row.file}>
                  <td className="px-4 py-3 font-medium text-slate-900">
                    {row.file}
                  </td>
                  <td className="px-4 py-3 text-slate-600">{row.step}</td>
                  <td className="px-4 py-3">
                    <span className="rounded-md bg-amber-100 px-2 py-1 text-xs font-medium text-amber-800">
                      {row.status}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <aside className="grid gap-4">
        <section className="rounded-lg border border-slate-200 bg-white p-4">
          <h3 className="text-base font-semibold text-slate-950">
            {isVietnamese ? "Tìm nhanh" : "Quick search"}
          </h3>
          <label className="mt-3 block text-sm font-medium text-slate-700">
            {isVietnamese ? "Tìm trong thư viện" : "Search library"}
            <input
              className="mt-2 w-full rounded-md border border-slate-300 px-3 py-2 text-sm outline-none focus:border-cyan-700 focus:ring-2 focus:ring-cyan-700/15"
              placeholder={
                isVietnamese
                  ? "Transcript, tóm tắt, ghi chú, tags"
                  : "Transcript, summary, notes, tags"
              }
              type="search"
            />
          </label>
        </section>

        <section className="rounded-lg border border-slate-200 bg-white p-4">
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-base font-semibold text-slate-950">
              Categories
            </h3>
            <button
              type="button"
              className="text-sm font-medium text-cyan-800 hover:text-cyan-950"
              onClick={() => onRouteChange("categories")}
            >
              {isVietnamese ? "Quản lý" : "Manage"}
            </button>
          </div>
          <div className="mt-3 flex flex-wrap gap-2">
            {categoryRows.map((category) => (
              <span
                key={category}
                className="rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1 text-sm text-slate-700"
              >
                {category}
              </span>
            ))}
          </div>
        </section>

        <section className="rounded-lg border border-slate-200 bg-white p-4">
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-base font-semibold text-slate-950">
              {isVietnamese ? "Ghi chú gần đây" : "Recent notes"}
            </h3>
          </div>
          <div className="mt-3 grid gap-2">
            {recentNotes.length === 0 && (
              <p className="text-sm text-slate-600">
                {isVietnamese ? "Chưa có ghi chú" : "No recent notes"}
              </p>
            )}
            {recentNotes.map((note) => (
              <button
                className="rounded-md border border-slate-200 bg-slate-50 px-3 py-2 text-left text-sm text-slate-700"
                key={note.videoId}
                onClick={() => onOpenDetail?.(note.videoId)}
                type="button"
              >
                {note.markdown.slice(0, 96) || note.videoId}
              </button>
            ))}
          </div>
        </section>
      </aside>
    </div>
  );
}
