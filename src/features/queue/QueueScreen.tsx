import { useEffect, useState } from "react";

import {
  listProcessingJobs,
  transitionProcessingJob,
  type JobStatus,
  type ProcessingJob,
} from "../../lib/tauri";

export interface QueueApi {
  listProcessingJobs: () => Promise<ProcessingJob[]>;
  transitionProcessingJob: (
    jobId: string,
    nextStatus: JobStatus,
    errorMessage?: string,
  ) => Promise<ProcessingJob>;
}

interface QueueScreenProps {
  api?: QueueApi;
}

const defaultApi: QueueApi = {
  listProcessingJobs,
  transitionProcessingJob,
};

export function QueueScreen({ api = defaultApi }: QueueScreenProps) {
  const [jobs, setJobs] = useState<ProcessingJob[]>([]);
  const [status, setStatus] = useState("Loading queue");

  useEffect(() => {
    let isCurrent = true;

    void api
      .listProcessingJobs()
      .then((records) => {
        if (!isCurrent) {
          return;
        }

        setJobs(records);
        setStatus(records.length > 0 ? "Queue loaded" : "Queue empty");
      })
      .catch(() => {
        if (isCurrent) {
          setStatus("Queue unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api]);

  async function transition(job: ProcessingJob, nextStatus: JobStatus) {
    setStatus("Updating queue");
    const updated = await api.transitionProcessingJob(job.id, nextStatus);
    setJobs((current) =>
      current.map((record) => (record.id === updated.id ? updated : record)),
    );
    setStatus("Queue updated");
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            Processing
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            Processing Queue
          </h3>
        </div>
        <p className="text-sm font-semibold text-slate-700" role="status">
          {status}
        </p>
      </div>

      {jobs.length === 0 ? (
        <section className="rounded-md border border-stone-300 bg-white p-6 text-sm font-semibold text-slate-700">
          No jobs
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
                  {job.status === "failed" && (
                    <button
                      className="h-9 rounded-md bg-slate-950 px-3 text-sm font-semibold text-white"
                      onClick={() => void transition(job, "pending")}
                      type="button"
                    >
                      Retry
                    </button>
                  )}
                  {!["completed", "failed", "cancelled"].includes(job.status) && (
                    <button
                      className="h-9 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900"
                      onClick={() => void transition(job, "cancelled")}
                      type="button"
                    >
                      Cancel
                    </button>
                  )}
                  <button
                    className="h-9 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900"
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
                  {formatStatus(job.status)}
                </p>
              </div>

              {job.errorMessage && (
                <p className="mt-3 rounded-md bg-red-50 px-3 py-2 text-sm font-semibold text-red-800">
                  {job.errorMessage}
                </p>
              )}
            </article>
          ))}
        </section>
      )}
    </section>
  );
}

function formatStatus(status: string) {
  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
