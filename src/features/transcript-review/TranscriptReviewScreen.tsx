import type { AppLanguage } from "../../lib/tauri";
import {
  VideoDetailScreen,
  type VideoDetailApi,
} from "../video-detail/VideoDetailScreen";

interface TranscriptReviewScreenProps {
  api?: VideoDetailApi;
  language?: AppLanguage;
  videoId: string | null;
  initialSeekSeconds?: number | null;
  onOpenDetail?: (videoId: string) => void;
}

export function TranscriptReviewScreen({
  api,
  language = "english",
  videoId,
  initialSeekSeconds = null,
}: TranscriptReviewScreenProps) {
  return (
    <VideoDetailScreen
      api={api}
      initialSeekSeconds={initialSeekSeconds}
      language={language}
      videoId={videoId}
    />
  );
}
