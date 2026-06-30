# Export Formats

The app exports a completed record under `exports/<video_id>/`:

- `export.md`: title, summary, key points, chapters, notes, transcript
- `export.json`: video metadata, summary, note, transcript
- `export.docx`: Word-compatible OpenXML document with summary, notes, transcript
- `subtitle.srt`
- `subtitle.vtt`

Subtitle regeneration uses the reviewed transcript when available.
