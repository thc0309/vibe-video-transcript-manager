export type AppRouteId =
  | "dashboard"
  | "import"
  | "queue"
  | "library"
  | "search"
  | "categories"
  | "review"
  | "detail"
  | "settings";

export interface AppRoute {
  id: AppRouteId;
  label: string;
  section: "Workflows" | "Library" | "System";
  eyebrow: string;
  title: string;
  description: string;
  primaryAction: string;
  metrics: Array<{
    label: string;
    value: string;
  }>;
}

export const appRoutes: AppRoute[] = [
  {
    id: "dashboard",
    label: "Dashboard",
    section: "Workflows",
    eyebrow: "Today",
    title: "Dashboard",
    description:
      "Track imports, review readiness, queue health, recent notes, and category coverage from one operational view.",
    primaryAction: "Import video",
    metrics: [
      { label: "Videos", value: "0" },
      { label: "Waiting review", value: "0" },
      { label: "Queue", value: "Idle" },
    ],
  },
  {
    id: "import",
    label: "Import",
    section: "Workflows",
    eyebrow: "Intake",
    title: "Import Video",
    description:
      "Prepare linked-file and copy-to-library import flows with storage mode, language, category, and processing choices.",
    primaryAction: "Choose files",
    metrics: [
      { label: "Mode", value: "Linked" },
      { label: "Language", value: "Auto" },
      { label: "Quality", value: "High" },
    ],
  },
  {
    id: "queue",
    label: "Queue",
    section: "Workflows",
    eyebrow: "Processing",
    title: "Processing Queue",
    description:
      "Monitor extraction, chunking, local transcription, retries, cancellation, progress, and job logs.",
    primaryAction: "Review jobs",
    metrics: [
      { label: "Active", value: "0" },
      { label: "Failed", value: "0" },
      { label: "Logs", value: "Clean" },
    ],
  },
  {
    id: "library",
    label: "Library",
    section: "Library",
    eyebrow: "Browse",
    title: "Library",
    description:
      "Browse video records with status visibility, category filters, tag filters, sorting, and compact scan-friendly rows.",
    primaryAction: "View library",
    metrics: [
      { label: "Visible", value: "0" },
      { label: "Tags", value: "0" },
      { label: "Categories", value: "0" },
    ],
  },
  {
    id: "search",
    label: "Search",
    section: "Library",
    eyebrow: "Retrieval",
    title: "Search",
    description:
      "Search transcript, summary, notes, tags, categories, and keywords with timestamped result placeholders.",
    primaryAction: "Search library",
    metrics: [
      { label: "Index", value: "Empty" },
      { label: "Results", value: "0" },
      { label: "FTS", value: "Ready" },
    ],
  },
  {
    id: "categories",
    label: "Categories/Tags",
    section: "Library",
    eyebrow: "Organization",
    title: "Categories & Tags",
    description:
      "Manage default categories, merge tags, browse related videos, and keep metadata consistent.",
    primaryAction: "Manage taxonomy",
    metrics: [
      { label: "Defaults", value: "12" },
      { label: "Custom", value: "0" },
      { label: "Merges", value: "0" },
    ],
  },
  {
    id: "review",
    label: "Transcript Review",
    section: "Workflows",
    eyebrow: "Quality gate",
    title: "Transcript Review",
    description:
      "Review timestamped draft transcript segments, save corrections, and approve transcript text before AI summary.",
    primaryAction: "Open review",
    metrics: [
      { label: "Drafts", value: "0" },
      { label: "Approved", value: "0" },
      { label: "Cloud eligible", value: "0" },
    ],
  },
  {
    id: "detail",
    label: "Video Detail",
    section: "Library",
    eyebrow: "Record",
    title: "Video Detail",
    description:
      "Inspect player, metadata, category, tags, summaries, chapters, keywords, transcript, notes, and export actions.",
    primaryAction: "Open record",
    metrics: [
      { label: "Summary", value: "None" },
      { label: "Notes", value: "0" },
      { label: "Exports", value: "0" },
    ],
  },
  {
    id: "settings",
    label: "Settings",
    section: "System",
    eyebrow: "Controls",
    title: "Settings",
    description:
      "Configure library folder, FFmpeg, whisper.cpp, model path, AI provider, privacy, storage, and cleanup behavior.",
    primaryAction: "Open settings",
    metrics: [
      { label: "Privacy", value: "Review first" },
      { label: "Provider", value: "Unset" },
      { label: "Cleanup", value: "On" },
    ],
  },
];

export function getRouteById(routeId: AppRouteId) {
  return appRoutes.find((route) => route.id === routeId) ?? appRoutes[0];
}
