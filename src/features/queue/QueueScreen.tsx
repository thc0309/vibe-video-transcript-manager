import { useEffect, useState } from "react";

import {
  listProcessingJobs,
  processProcessingJob,
  readProcessingLog,
  transitionProcessingJob,
  type JobStatus,
  type ProcessingJob,
  type AppLanguage,
} from "../../lib/tauri";

export interface QueueApi {
  listProcessingJobs: () => Promise<ProcessingJob[]>;
  transitionProcessingJob: (
    jobId: string,
    nextStatus: JobStatus,
    errorMessage?: string,
  ) => Promise<ProcessingJob>;
  processProcessingJob: (jobId: string) => Promise<ProcessingJob>;
  readProcessingLog: (jobId: string) => Promise<string>;
}

interface QueueScreenProps {
  api?: QueueApi;
  language?: AppLanguage;
}

const defaultApi: QueueApi = {
  listProcessingJobs,
  processProcessingJob,
  readProcessingLog,
  transitionProcessingJob,
};

export function QueueScreen({
  api = defaultApi,
  language = "english",
}: QueueScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [jobs, setJobs] = useState<ProcessingJob[]>([]);
  const [status, setStatus] = useState(
    isVietnamese ? "Đang tải hàng đợi" : "Loading queue",
  );
  const [activeJobId, setActiveJobId] = useState<string | null>(null);
  const [jobLogs, setJobLogs] = useState<Record<string, string>>({});

  useEffect(() => {
    let isCurrent = true;

    void api
      .listProcessingJobs()
      .then((records) => {
        if (!isCurrent) {
          return;
        }

        setJobs(records);
        setStatus(
          records.length > 0
            ? isVietnamese
              ? "Đã tải hàng đợi"
              : "Queue loaded"
            : isVietnamese
              ? "Hàng đợi trống"
              : "Queue empty",
        );
      })
      .catch(() => {
        if (isCurrent) {
          setStatus(isVietnamese ? "Không thể tải hàng đợi" : "Queue unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese]);

  async function transition(job: ProcessingJob, nextStatus: JobStatus) {
    setActiveJobId(job.id);
    setStatus(isVietnamese ? "Đang cập nhật hàng đợi" : "Updating queue");

    try {
      const updated = await api.transitionProcessingJob(job.id, nextStatus);
      updateJob(updated);
      setStatus(isVietnamese ? "Đã cập nhật hàng đợi" : "Queue updated");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Cập nhật hàng đợi lỗi" : "Queue update failed"));
    } finally {
      setActiveJobId(null);
    }
  }

  async function process(job: ProcessingJob) {
    setActiveJobId(job.id);
    setStatus(isVietnamese ? "Đang xử lý job" : "Processing job");

    try {
      const updated = await api.processProcessingJob(job.id);
      updateJob(updated);
      setStatus(isVietnamese ? "Xử lý hoàn tất" : "Processing complete");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Xử lý lỗi" : "Processing failed"));
      void loadLog(job);
      void refreshQueue();
    } finally {
      setActiveJobId(null);
    }
  }

  async function loadLog(job: ProcessingJob) {
    setStatus(isVietnamese ? "Đang tải logs" : "Loading logs");

    try {
      const log = await api.readProcessingLog(job.id);
      setJobLogs((current) => ({
        ...current,
        [job.id]: log || (isVietnamese ? "Không có logs" : "No logs"),
      }));
      setStatus(isVietnamese ? "Đã tải logs" : "Logs loaded");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Không thể tải logs" : "Logs unavailable"));
    }
  }

  async function refreshQueue() {
    const records = await api.listProcessingJobs();
    setJobs(records);
  }

  function updateJob(updated: ProcessingJob) {
    setJobs((current) =>
      current.map((record) => (record.id === updated.id ? updated : record)),
    );
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Xử lý" : "Processing"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {isVietnamese ? "Hàng Đợi Xử Lý" : "Processing Queue"}
          </h3>
        </div>
        <p className="text-sm font-semibold text-slate-700" role="status">
          {status}
        </p>
      </div>

      {jobs.length === 0 ? (
        <section className="rounded-md border border-stone-300 bg-white p-6 text-sm font-semibold text-slate-700">
          {isVietnamese ? "Không có job" : "No jobs"}
        </section>
      ) : (
        <section className="grid gap-3">
          {jobs.map((job) => (
            <article
              className="rounded-md border border-stone-300 bg-white p-4 shadow-sm"
              key={job.id}
            >
              <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
                <div className="min-w-0">
                  <p className="truncate text-sm font-semibold text-slate-950">
                    {job.videoId}
                  </p>
                  <p className="mt-1 text-sm text-slate-600">{job.currentStep}</p>
                </div>
                <div className="flex flex-wrap gap-2">
                  {job.status === "pending" && (
                    <button
                      className="h-9 rounded-md bg-slate-950 px-3 text-sm font-semibold text-white disabled:cursor-not-allowed disabled:bg-slate-500"
                      disabled={activeJobId === job.id}
                      onClick={() => void process(job)}
                      type="button"
                    >
                      {activeJobId === job.id
                        ? isVietnamese
                          ? "Đang chạy"
                          : "Running"
                        : isVietnamese
                          ? "Chạy"
                          : "Run"}
                    </button>
                  )}
                  {job.status === "failed" && (
                    <button
                      className="h-9 rounded-md bg-slate-950 px-3 text-sm font-semibold text-white disabled:cursor-not-allowed disabled:bg-slate-500"
                      disabled={activeJobId === job.id}
                      onClick={() => void transition(job, "pending")}
                      type="button"
                    >
                      {isVietnamese ? "Thử lại" : "Retry"}
                    </button>
                  )}
                  {!["completed", "failed", "cancelled"].includes(job.status) && (
                    <button
                      className="h-9 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900 disabled:cursor-not-allowed disabled:text-slate-500"
                      disabled={activeJobId === job.id}
                      onClick={() => void transition(job, "cancelled")}
                      type="button"
                    >
                      {isVietnamese ? "Hủy" : "Cancel"}
                    </button>
                  )}
                  <button
                    className="h-9 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900"
                    onClick={() => void loadLog(job)}
                    type="button"
                  >
                    Logs
                  </button>
                </div>
              </div>

              <div className="mt-3 flex items-center gap-3">
                <div className="h-2 flex-1 overflow-hidden rounded-full bg-stone-200">
                  <div
                    className="h-full bg-emerald-600"
                    style={{ width: `${job.progressPercent}%` }}
                  />
                </div>
                <p className="w-28 text-right text-sm font-semibold text-slate-700">
                  {formatStatus(job.status, language)}
                </p>
              </div>

              {job.errorMessage && (
                <p className="mt-3 rounded-md bg-red-50 px-3 py-2 text-sm font-semibold text-red-800">
                  {job.errorMessage}
                </p>
              )}

              {jobLogs[job.id] && (
                <pre className="mt-3 max-h-72 min-w-0 w-full overflow-auto whitespace-pre-wrap break-all rounded-md bg-slate-950 p-3 text-xs leading-5 text-slate-100">
                  {jobLogs[job.id]}
                </pre>
              )}
            </article>
          ))}
        </section>
      )}
    </section>
  );
}

function errorMessage(error: unknown, fallback: string) {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string" && error.trim()) {
    return error;
  }

  return fallback;
}

function formatStatus(status: string, language: AppLanguage = "english") {
  if (language === "vietnamese") {
    const labels: Record<string, string> = {
      pending: "Đang chờ",
      extracting_audio: "Đang tách audio",
      transcribing: "Đang transcribe",
      waiting_review: "Chờ review",
      transcript_approved: "Transcript đã duyệt",
      summarizing: "Đang tóm tắt",
      completed: "Hoàn tất",
      failed: "Lỗi",
      cancelled: "Đã hủy",
    };

    return labels[status] ?? status;
  }

  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
