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

  const src = sourcePath ? `file://${sourcePath}` : "";

  return (
    <div className="overflow-hidden rounded-md border border-stone-300 bg-black">
      <video
        aria-label="Video player"
        className="aspect-video w-full bg-black"
        controls
        ref={videoRef}
        src={src}
      />
    </div>
  );
}
