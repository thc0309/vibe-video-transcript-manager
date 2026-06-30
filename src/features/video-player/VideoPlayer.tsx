import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useRef } from "react";

interface VideoPlayerProps {
  sourcePath: string;
  seekSeconds?: number | null;
}

export function VideoPlayer({ sourcePath, seekSeconds = null }: VideoPlayerProps) {
  const videoRef = useRef<HTMLVideoElement | null>(null);

  useEffect(() => {
    if (seekSeconds == null || !videoRef.current) {
      return;
    }

    videoRef.current.currentTime = seekSeconds;
  }, [seekSeconds]);

  const src = sourcePath
    ? "__TAURI_INTERNALS__" in window
      ? convertFileSrc(sourcePath, "asset")
      : toBrowserFileUrl(sourcePath)
    : "";

  return (
    <div className="aspect-video overflow-hidden rounded-md border border-stone-300 bg-black">
      <video
        aria-label="Video player"
        className="h-full w-full bg-black"
        controls
        ref={videoRef}
        src={src}
      />
    </div>
  );
}

function toBrowserFileUrl(sourcePath: string) {
  if (sourcePath.startsWith("/")) {
    return `file://${encodeURI(sourcePath)}`;
  }

  return `file:///${encodeURI(sourcePath.replace(/\\/g, "/"))}`;
}
