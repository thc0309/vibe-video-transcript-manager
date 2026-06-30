import { useEffect, useMemo, useState } from "react";

import {
  approveTranscript,
  exportVideoArtifacts,
  generateVideoSummary,
  loadVideoDetail,
  saveTranscriptReview,
  saveVideoNote,
  tauriErrorMessage,
  type AppLanguage,
  type TranscriptSegment,
  type VideoDetail,
  type VideoNote,
} from "../../lib/tauri";
import { VideoPlayer } from "../video-player/VideoPlayer";

export interface VideoDetailApi {
  loadVideoDetail: (videoId: string) => Promise<VideoDetail>;
  saveTranscriptReview: (input: {
    videoId: string;
    segments: Array<{ id: number; reviewedText: string }>;
  }) => Promise<TranscriptSegment[]>;
  approveTranscript: (videoId: string) => Promise<void | unknown>;
  saveVideoNote: (input: { videoId: string; markdown: string }) => Promise<VideoNote>;
  generateVideoSummary: (videoId: string) => Promise<VideoDetail>;
  exportVideoArtifacts: (videoId: string, suggestedName?: string) => Promise<boolean>;
}

interface VideoDetailScreenProps {
  api?: VideoDetailApi;
  language?: AppLanguage;
  videoId: string | null;
  initialSeekSeconds?: number | null;
}

const defaultApi: VideoDetailApi = {
  loadVideoDetail,
  saveTranscriptReview,
  approveTranscript,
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
  const [editedSegments, setEditedSegments] = useState<Record<number, string>>({});
  const [isBusy, setIsBusy] = useState(false);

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
        setEditedSegments(
          Object.fromEntries(
            nextDetail.transcriptSegments.map((segment) => [
              segment.id,
              segment.reviewedText ?? segment.rawText,
            ]),
          ),
        );
        setStatus(isVietnamese ? "Đã tải chi tiết video" : "Video detail loaded");
      })
      .catch((error) => {
        if (isCurrent) {
          setStatus(tauriErrorMessage(error, "Video detail unavailable"));
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese, videoId]);
  const seekSeconds = manualSeekSeconds ?? initialSeekSeconds;
  const reviewReady = useMemo(
    () => detail?.transcriptSegments.every((segment) => {
      const value = editedSegments[segment.id] ?? "";
      return value.trim().length > 0;
    }) ?? false,
    [detail, editedSegments],
  );

  async function handleSave() {
    if (!detail) {
      return;
    }

    setIsBusy(true);
    setStatus(isVietnamese ? "Đang lưu" : "Saving");
    try {
      const transcriptSegments = await api.saveTranscriptReview({
        videoId: detail.video.id,
        segments: detail.transcriptSegments.map((segment) => ({
          id: segment.id,
          reviewedText: editedSegments[segment.id] ?? segment.rawText,
        })),
      });
      const note = await api.saveVideoNote({
        videoId: detail.video.id,
        markdown: noteMarkdown,
      });

      const nextStatus =
        reviewReady && detail.video.status !== "transcript_approved"
          ? "transcript_approved"
          : detail.video.status;

      if (nextStatus === "transcript_approved" && detail.video.status !== "transcript_approved") {
        await api.approveTranscript(detail.video.id);
      }

      setDetail({
        ...detail,
        video: { ...detail.video, status: nextStatus },
        transcriptSegments,
        note,
      });
      setStatus(
        nextStatus === "transcript_approved"
          ? isVietnamese
            ? "Đã lưu và approve transcript"
            : "Saved and approved"
          : isVietnamese
            ? "Đã lưu"
            : "Saved",
      );
    } catch (error) {
      setStatus(tauriErrorMessage(error, "Save failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleGenerateSummary() {
    if (!detail) {
      return;
    }
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang tạo summary" : "Generating summary");
    try {
      const nextDetail = await api.generateVideoSummary(detail.video.id);
      setDetail(nextDetail);
      setNoteMarkdown(nextDetail.note.markdown);
      setEditedSegments(
        Object.fromEntries(
          nextDetail.transcriptSegments.map((segment) => [
            segment.id,
            segment.reviewedText ?? segment.rawText,
          ]),
        ),
      );
      setStatus(isVietnamese ? "Đã tạo summary" : "Summary generated");
    } catch (error) {
      setStatus(tauriErrorMessage(error, "Summary generation failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleExport() {
    if (!detail) {
      return;
    }
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang export" : "Exporting");
    try {
      const exported = await api.exportVideoArtifacts(detail.video.id, detail.video.title);
      if (exported) {
        setStatus(isVietnamese ? "Đã tải file export" : "Export downloaded");
      } else {
        setStatus(isVietnamese ? "Đã hủy export" : "Export cancelled");
      }
    } catch (error) {
      setStatus(tauriErrorMessage(error, "Export failed"));
    } finally {
      setIsBusy(false);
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
            {isVietnamese ? "Review và bản ghi" : "Review and record"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {detail?.video.title ?? (isVietnamese ? "Chi tiết video" : "Video detail")}
          </h3>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            className="h-10 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white disabled:bg-slate-500"
            disabled={isBusy || !detail}
            onClick={() => void handleSave()}
            type="button"
          >
            {isVietnamese ? "Lưu" : "Save"}
          </button>
          <button
            className="h-10 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white disabled:bg-slate-500"
            disabled={isBusy || detail?.video.status !== "transcript_approved"}
            onClick={() => void handleGenerateSummary()}
            type="button"
          >
            {isVietnamese ? "Tạo summary" : "Generate summary"}
          </button>
          <button
            className="h-10 rounded-md border border-stone-300 bg-white px-4 text-sm font-semibold text-slate-900"
            disabled={isBusy || !detail}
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
              <div className="mb-3 flex items-center justify-between gap-3">
                <h4 className="text-lg font-semibold text-slate-950">
                  {isVietnamese ? "Review transcript" : "Transcript review"}
                </h4>
                <p className="text-sm text-slate-600">{detail.video.status}</p>
              </div>
              <div className="grid max-h-[36rem] gap-3 overflow-auto">
                {detail.transcriptSegments.map((segment) => (
                  <article
                    className="rounded-md border border-stone-200 bg-stone-50 p-3"
                    key={segment.id}
                  >
                    <button
                      className="text-sm font-semibold text-emerald-700"
                      onClick={() => setManualSeekSeconds(segment.startTimeSeconds)}
                      type="button"
                    >
                      {formatTimestamp(segment.startTimeSeconds)}
                    </button>
                    <p className="mt-2 text-sm text-slate-500">{segment.rawText}</p>
                    <textarea
                      aria-label={`Reviewed transcript ${segment.segmentIndex + 1}`}
                      className="mt-2 min-h-24 w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-sm text-slate-900 outline-none focus:border-emerald-600"
                      onChange={(event) =>
                        setEditedSegments((current) => ({
                          ...current,
                          [segment.id]: event.target.value,
                        }))
                      }
                      value={editedSegments[segment.id] ?? ""}
                    />
                  </article>
                ))}
              </div>
            </section>
          </div>
          <aside className="grid content-start gap-4 self-start">
            <section className="self-start rounded-md border border-stone-300 bg-white p-4 shadow-sm">
              <h4 className="text-lg font-semibold text-slate-950">
                {isVietnamese ? "Summary" : "Summary"}
              </h4>
              {detail.summary ? (
                <div className="mt-3 grid max-h-[28rem] gap-4 overflow-y-auto pr-1">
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
            <section className="self-start rounded-md border border-stone-300 bg-white p-4 shadow-sm">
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

function formatTimestamp(seconds: number) {
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600)
    .toString()
    .padStart(2, "0");
  const minutes = Math.floor((total % 3600) / 60)
    .toString()
    .padStart(2, "0");
  const remaining = Math.floor(total % 60)
    .toString()
    .padStart(2, "0");
  return `${hours}:${minutes}:${remaining}`;
}
