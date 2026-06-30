# Release Checklist

Verified on 2026-06-30:

- `npm run lint`
- `npm test`
- `npm run build`
- `cd src-tauri && cargo test`
- `npm run tauri build`

Implemented flows:

- Import
- Queue processing and log viewing
- Transcript review and approval
- Provider-based summary generation
- Search with timestamped transcript hits
- Notes
- Category and tag maintenance
- Markdown / JSON / DOCX / SRT / VTT export

Still open before MVP release decision:

- T30 long-video stability pass with a real 1-2 hour sample
- Manual end-to-end smoke test on packaged app
- Windows packaging validation
