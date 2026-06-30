import type { AppLanguage } from "../lib/tauri";

export type AppRouteId =
  | "dashboard"
  | "import"
  | "queue"
  | "library"
  | "search"
  | "categories"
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
    id: "detail",
    label: "Content Detail",
    section: "Library",
    eyebrow: "Detail",
    title: "Content Detail",
    description:
      "Review transcript, inspect video, edit notes, generate summaries, and export from one unified detail view.",
    primaryAction: "Open detail",
    metrics: [
      { label: "Summary", value: "None" },
      { label: "Notes", value: "0" },
      { label: "Review", value: "Ready" },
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

const vietnameseRoutes: Record<AppRouteId, Partial<AppRoute>> = {
  dashboard: {
    label: "Tổng quan",
    section: "Workflows",
    eyebrow: "Hôm nay",
    title: "Tổng quan",
    description:
      "Theo dõi import, trạng thái review, hàng đợi, ghi chú mới và phân loại từ một màn hình vận hành.",
    primaryAction: "Import video",
    metrics: [
      { label: "Video", value: "0" },
      { label: "Chờ review", value: "0" },
      { label: "Hàng đợi", value: "Rảnh" },
    ],
  },
  import: {
    label: "Import",
    eyebrow: "Nạp dữ liệu",
    title: "Import Video",
    description:
      "Chuẩn bị luồng link file hoặc copy vào thư viện với chế độ lưu trữ, ngôn ngữ, phân loại và xử lý.",
    primaryAction: "Chọn file",
    metrics: [
      { label: "Chế độ", value: "Linked" },
      { label: "Ngôn ngữ", value: "Auto" },
      { label: "Chất lượng", value: "Cao" },
    ],
  },
  queue: {
    label: "Hàng đợi",
    eyebrow: "Xử lý",
    title: "Hàng Đợi Xử Lý",
    description:
      "Theo dõi extract audio, chunking, transcription cục bộ, retry, cancel, tiến độ và logs.",
    primaryAction: "Xem jobs",
    metrics: [
      { label: "Đang chạy", value: "0" },
      { label: "Lỗi", value: "0" },
      { label: "Logs", value: "Sạch" },
    ],
  },
  library: {
    label: "Thư viện",
    section: "Library",
    eyebrow: "Duyệt",
    title: "Thư viện",
    description:
      "Duyệt video với trạng thái, bộ lọc category/tag, sắp xếp và hàng dữ liệu dễ scan.",
    primaryAction: "Xem thư viện",
    metrics: [
      { label: "Hiển thị", value: "0" },
      { label: "Tags", value: "0" },
      { label: "Categories", value: "0" },
    ],
  },
  search: {
    label: "Tìm kiếm",
    eyebrow: "Truy xuất",
    title: "Tìm kiếm",
    description:
      "Tìm trong transcript, summary, notes, tags, categories và keywords với kết quả theo timestamp.",
    primaryAction: "Tìm thư viện",
    metrics: [
      { label: "Index", value: "Trống" },
      { label: "Kết quả", value: "0" },
      { label: "FTS", value: "Sẵn sàng" },
    ],
  },
  categories: {
    label: "Categories/Tags",
    eyebrow: "Tổ chức",
    title: "Categories & Tags",
    description:
      "Quản lý category mặc định, merge tags, duyệt video liên quan và giữ metadata nhất quán.",
    primaryAction: "Quản lý taxonomy",
  },
  detail: {
    label: "Chi tiết nội dung",
    eyebrow: "Chi tiết",
    title: "Chi tiết nội dung",
    description:
      "Xem transcript, video, ghi chú, summary và export từ một màn hình chi tiết tập trung.",
    primaryAction: "Mở chi tiết",
    metrics: [
      { label: "Summary", value: "Chưa có" },
      { label: "Notes", value: "0" },
      { label: "Review", value: "Sẵn sàng" },
    ],
  },
  settings: {
    label: "Cài đặt",
    section: "System",
    eyebrow: "Điều khiển",
    title: "Cài đặt",
    description:
      "Cấu hình thư mục thư viện, FFmpeg, whisper.cpp, model, AI provider, privacy, storage và cleanup.",
    primaryAction: "Mở cài đặt",
    metrics: [
      { label: "Privacy", value: "Review trước" },
      { label: "Provider", value: "Chưa đặt" },
      { label: "Cleanup", value: "Bật" },
    ],
  },
};

const sectionLabels: Record<AppLanguage, Record<AppRoute["section"], string>> = {
  english: {
    Workflows: "Workflows",
    Library: "Library",
    System: "System",
  },
  vietnamese: {
    Workflows: "Quy trình",
    Library: "Thư viện",
    System: "Hệ thống",
  },
};

export function getAppRoutes(language: AppLanguage = "english") {
  if (language === "english") {
    return appRoutes;
  }

  return appRoutes.map((route) => ({
    ...route,
    ...vietnameseRoutes[route.id],
  }));
}

export function getRouteSections(language: AppLanguage = "english") {
  const labels = sectionLabels[language];

  return ["Workflows", "Library", "System"].map((section) => ({
    id: section as AppRoute["section"],
    label: labels[section as AppRoute["section"]],
  }));
}

export function getRouteById(routeId: AppRouteId, language: AppLanguage = "english") {
  const routes = getAppRoutes(language);

  return routes.find((route) => route.id === routeId) ?? routes[0];
}
