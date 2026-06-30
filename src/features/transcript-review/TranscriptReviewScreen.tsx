import { useEffect, useMemo, useState } from "react";

import {
  approveTranscript,
  loadVideoDetail,
  saveTranscriptReview,
  type AppLanguage,
  type TranscriptSegment,
  type VideoDetail,
} from "../../lib/tauri";
import { VideoPlayer } from "../video-player/VideoPlayer";

export interface TranscriptReviewApi {
  loadVideoDetail: (videoId: string) => Promise<VideoDetail>;
  saveTranscriptReview: (input: {
    videoId: string;
    segments: Array<{ id: number; reviewedText: string }>;
  }) => Promise<TranscriptSegment[]>;
  approveTranscript: (videoId: string) => Promise<void | unknown>;
}

interface TranscriptReviewScreenProps {
  api?: TranscriptReviewApi;
  language?: AppLanguage;
  videoId: string | null;
  initialSeekSeconds?: number | null;
  onOpenDetail?: (videoId: string) => void;
}

const defaultApi: TranscriptReviewApi = {
  loadVideoDetail,
  saveTranscriptReview,
  approveTranscript,
};

export function TranscriptReviewScreen({
  api = defaultApi,
  language = "english",
  videoId,
  initialSeekSeconds = null,
  onOpenDetail,
}: TranscriptReviewScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [detail, setDetail] = useState<VideoDetail | null>(null);
  const [status, setStatus] = useState(
    isVietnamese ? "Chọn video để review" : "Choose a video to review",
  );
  const [editedSegments, setEditedSegments] = useState<Record<number, string>>({});
  const [manualSeekSeconds, setManualSeekSeconds] = useState<number | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  useEffect(() => {
    if (!videoId) {
      return;
    }

    let isCurrent = true;
    void api
      .loadVideoDetail(videoId)
      .then((nextDetail) => {
        if (!isCurrent) {
          return;
        }

        setDetail(nextDetail);
        setEditedSegments(
          Object.fromEntries(
            nextDetail.transcriptSegments.map((segment) => [
              segment.id,
              segment.reviewedText ?? segment.rawText,
            ]),
          ),
        );
        setStatus(isVietnamese ? "Đã tải transcript" : "Transcript loaded");
      })
      .catch((error) => {
        if (isCurrent) {
          setStatus(error instanceof Error ? error.message : "Transcript unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese, videoId]);

  const reviewReady = useMemo(
    () => detail?.transcriptSegments.every((segment) => {
      const value = editedSegments[segment.id] ?? "";
      return value.trim().length > 0;
    }) ?? false,
    [detail, editedSegments],
  );
  const seekSeconds = manualSeekSeconds ?? initialSeekSeconds;

  async function handleSave() {
    if (!detail) {
      return;
    }

    setIsBusy(true);
    setStatus(isVietnamese ? "Đang lưu transcript" : "Saving transcript");
    try {
      const saved = await api.saveTranscriptReview({
        videoId: detail.video.id,
        segments: detail.transcriptSegments.map((segment) => ({
          id: segment.id,
          reviewedText: editedSegments[segment.id] ?? segment.rawText,
        })),
      });
      setDetail({ ...detail, transcriptSegments: saved });
      setStatus(isVietnamese ? "Đã lưu transcript" : "Transcript saved");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Transcript save failed");
    } finally {
      setIsBusy(false);
    }
  }

  async function handleApprove() {
    if (!detail) {
      return;
    }
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang approve transcript" : "Approving transcript");
    try {
      await handleSave();
      await api.approveTranscript(detail.video.id);
      setStatus(isVietnamese ? "Đã approve transcript" : "Transcript approved");
      onOpenDetail?.(detail.video.id);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Transcript approval failed");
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
            {isVietnamese ? "Cổng chất lượng" : "Quality gate"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {detail?.video.title ?? (isVietnamese ? "Review transcript" : "Transcript review")}
          </h3>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            className="h-10 rounded-md border border-stone-300 bg-white px-4 text-sm font-semibold text-slate-900"
            disabled={isBusy || !detail}
            onClick={() => void handleSave()}
            type="button"
          >
            {isVietnamese ? "Lưu chỉnh sửa" : "Save edits"}
          </button>
          <button
            className="h-10 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white disabled:bg-slate-500"
            disabled={isBusy || !reviewReady}
            onClick={() => void handleApprove()}
            type="button"
          >
            {isVietnamese ? "Approve transcript" : "Approve transcript"}
          </button>
        </div>
      </div>

      <p className="text-sm font-semibold text-slate-700" role="status">
        {status}
      </p>

      {detail && (
        <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
          <div className="flex flex-col gap-4">
            <VideoPlayer
              seekSeconds={seekSeconds}
              sourcePath={detail.video.libraryPath ?? detail.video.sourcePath}
            />
            <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
              <dl className="grid gap-3 text-sm text-slate-700 sm:grid-cols-2">
                <div>
                  <dt className="font-semibold text-slate-950">Status</dt>
                  <dd>{detail.video.status}</dd>
                </div>
                <div>
                  <dt className="font-semibold text-slate-950">Storage</dt>
                  <dd>{detail.video.storageMode}</dd>
                </div>
              </dl>
            </section>
          </div>

          <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
            <div className="mb-3 flex items-center justify-between gap-3">
              <h4 className="text-lg font-semibold text-slate-950">
                {isVietnamese ? "Các đoạn transcript" : "Transcript segments"}
              </h4>
              <p className="text-sm text-slate-600">
                {detail.transcriptSegments.length}
              </p>
            </div>
            <div className="grid max-h-[70vh] gap-3 overflow-auto">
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
