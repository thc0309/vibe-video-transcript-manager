# Performance Notes

Status on 2026-06-30:

- Queue processing remains off the UI thread through Rust/Tauri commands.
- Transcript, summary, note, and keyword search use SQLite-backed storage and FTS refreshes.
- Cleanup continues to remove chunk temp files after processing when enabled.

Open validation still required for T30:

- Manual 1-2 hour sample video run
- Disk usage observation during chunking/transcription
- Resume/retry behavior under long-running failures
