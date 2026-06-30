import { useEffect, useState } from "react";

import {
  exportVideoArtifacts,
  generateVideoSummary,
  loadVideoDetail,
  saveVideoNote,
  type AppLanguage,
  type ExportPaths,
  type VideoDetail,
  type VideoNote,
} from "../../lib/tauri";
import { VideoPlayer } from "../video-player/VideoPlayer";

export interface VideoDetailApi {
  loadVideoDetail: (videoId: string) => Promise<VideoDetail>;
  saveVideoNote: (input: { videoId: string; markdown: string }) => Promise<VideoNote>;
  generateVideoSummary: (videoId: string) => Promise<VideoDetail>;
  exportVideoArtifacts: (videoId: string) => Promise<ExportPaths>;
}

interface VideoDetailScreenProps {
  api?: VideoDetailApi;
  language?: AppLanguage;
  videoId: string | null;
  initialSeekSeconds?: number | null;
}

const defaultApi: VideoDetailApi = {
  loadVideoDetail,
  saveVideoNote,
  generateVideoSummary,
  exportVideoArtifacts,
};

export function VideoDetailScreen({
  api = defaultApi,
  language = "english",
  videoId,
  initialSeekSeconds = null,
}: VideoDetailScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [detail, setDetail] = useState<VideoDetail | null>(null);
  const [noteMarkdown, setNoteMarkdown] = useState("");
  const [status, setStatus] = useState(
    isVietnamese ? "Chọn video để xem chi tiết" : "Choose a video to inspect",
  );
  const [manualSeekSeconds, setManualSeekSeconds] = useState<number | null>(null);

  useEffect(() => {
    if (!videoId) return;

    let isCurrent = true;
    void api
      .loadVideoDetail(videoId)
      .then((nextDetail) => {
        if (!isCurrent) {
          return;
        }
        setDetail(nextDetail);
        setNoteMarkdown(nextDetail.note.markdown);
        setStatus(isVietnamese ? "Đã tải chi tiết video" : "Video detail loaded");
      })
      .catch((error) => {
        if (isCurrent) {
          setStatus(error instanceof Error ? error.message : "Video detail unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese, videoId]);
  const seekSeconds = manualSeekSeconds ?? initialSeekSeconds;

  async function handleSaveNote() {
    if (!detail) {
      return;
    }
    setStatus(isVietnamese ? "Đang lưu ghi chú" : "Saving notes");
    try {
      const note = await api.saveVideoNote({
        videoId: detail.video.id,
        markdown: noteMarkdown,
      });
      setDetail({ ...detail, note });
      setStatus(isVietnamese ? "Đã lưu ghi chú" : "Notes saved");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Notes save failed");
    }
  }

  async function handleGenerateSummary() {
    if (!detail) {
      return;
    }
    setStatus(isVietnamese ? "Đang tạo summary" : "Generating summary");
    try {
      const nextDetail = await api.generateVideoSummary(detail.video.id);
      setDetail(nextDetail);
      setNoteMarkdown(nextDetail.note.markdown);
      setStatus(isVietnamese ? "Đã tạo summary" : "Summary generated");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Summary generation failed");
    }
  }

  async function handleExport() {
    if (!detail) {
      return;
    }
    setStatus(isVietnamese ? "Đang export" : "Exporting");
    try {
      const paths = await api.exportVideoArtifacts(detail.video.id);
      setStatus(
        `${isVietnamese ? "Đã export" : "Exported"}: ${paths.markdownPath}`,
      );
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Export failed");
    }
  }

  if (!videoId) {
    return (
      <section className="mx-auto max-w-6xl rounded-md border border-stone-300 bg-white p-6 text-sm font-semibold text-slate-700">
        {status}
      </section>
    );
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Bản ghi" : "Record"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {detail?.video.title ?? (isVietnamese ? "Chi tiết video" : "Video detail")}
          </h3>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            className="h-10 rounded-md border border-stone-300 bg-white px-4 text-sm font-semibold text-slate-900"
            onClick={() => void handleSaveNote()}
            type="button"
          >
            {isVietnamese ? "Lưu ghi chú" : "Save note"}
          </button>
          <button
            className="h-10 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white disabled:bg-slate-500"
            disabled={detail?.video.status !== "transcript_approved"}
            onClick={() => void handleGenerateSummary()}
            type="button"
          >
            {isVietnamese ? "Tạo summary" : "Generate summary"}
          </button>
          <button
            className="h-10 rounded-md border border-stone-300 bg-white px-4 text-sm font-semibold text-slate-900"
            onClick={() => void handleExport()}
            type="button"
          >
            Export
          </button>
        </div>
      </div>

      <p className="text-sm font-semibold text-slate-700" role="status">
        {status}
      </p>

      {detail && (
        <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_380px]">
          <div className="grid gap-4">
            <VideoPlayer
              seekSeconds={seekSeconds}
              sourcePath={detail.video.libraryPath ?? detail.video.sourcePath}
            />
            <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
              <h4 className="text-lg font-semibold text-slate-950">
                {isVietnamese ? "Summary" : "Summary"}
              </h4>
              {detail.summary ? (
                <div className="mt-3 grid gap-4">
                  <div>
                    <p className="text-sm font-semibold text-slate-950">
                      {detail.summary.titleSuggestion ?? detail.video.title}
                    </p>
                    <p className="mt-1 text-sm text-slate-600">
                      {detail.summary.shortSummary}
                    </p>
                  </div>
                  <div>
                    <p className="text-sm font-semibold text-slate-950">Key points</p>
                    <ul className="mt-2 space-y-2 text-sm text-slate-700">
                      {detail.summary.keyPoints.map((point) => (
                        <li key={point}>{point}</li>
                      ))}
                    </ul>
                  </div>
                  <div>
                    <p className="text-sm font-semibold text-slate-950">Chapters</p>
                    <div className="mt-2 grid gap-2">
                      {detail.summary.chapters.map((chapter) => (
                        <button
                          className="rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-left text-sm text-slate-800"
                          key={`${chapter.title}-${chapter.startTimeSeconds}`}
                          onClick={() => setManualSeekSeconds(chapter.startTimeSeconds)}
                          type="button"
                        >
                          {chapter.title}
                        </button>
                      ))}
                    </div>
                  </div>
                </div>
              ) : (
                <p className="mt-3 text-sm text-slate-600">
                  {isVietnamese ? "Chưa có summary" : "No summary yet"}
                </p>
              )}
            </section>
            <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
              <h4 className="text-lg font-semibold text-slate-950">Transcript</h4>
              <div className="mt-3 grid max-h-96 gap-2 overflow-auto">
                {detail.transcriptSegments.map((segment) => (
                  <button
                    className="rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-left text-sm text-slate-800"
                    key={segment.id}
                    onClick={() => setManualSeekSeconds(segment.startTimeSeconds)}
                    type="button"
                  >
                    {segment.reviewedText ?? segment.rawText}
                  </button>
                ))}
              </div>
            </section>
          </div>
          <aside className="grid gap-4">
            <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
              <h4 className="text-lg font-semibold text-slate-950">Notes</h4>
              <textarea
                aria-label="General notes"
                className="mt-3 min-h-64 w-full rounded-md border border-stone-300 px-3 py-2 text-sm text-slate-900 outline-none focus:border-emerald-600"
                onChange={(event) => setNoteMarkdown(event.target.value)}
                value={noteMarkdown}
              />
            </section>
          </aside>
        </div>
      )}
    </section>
  );
}
