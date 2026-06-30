# Spec: Personal Video Knowledge Library

Status: Implementation complete through Phase 8 and most of Phase 9; manual performance/release gates remain

Source: `/Users/chuongtong/Project/personal-video-knowledge-library-plan.md`

## Objective

Build a local-first desktop application for Windows and macOS that lets a technical individual import personal, learning, or research videos; transcribe them accurately with local speech-to-text; review and correct transcripts; generate Vietnamese AI summaries and metadata from approved transcripts; store everything in a searchable personal library; and export the results.

The product optimizes for transcript accuracy over processing speed.

Primary users:

- Individual users.
- Technical or semi-technical users.
- Users managing long-form videos, commonly 1-2 hours and 1-5 GB.

Core user outcomes:

- Import one or many local video files.
- Keep videos linked from their original path or copied into the app library.
- Produce timestamped transcript segments using local processing.
- Review and approve transcript text before any cloud AI call.
- Generate Vietnamese summaries, title, description, category, tags, keywords, and chapters.
- Search across metadata, transcript, summary, tags, keywords, and notes.
- Open search results at the relevant video timestamp.
- Export video knowledge artifacts to Markdown, Word, JSON, SRT, and VTT.

## Scope

### MVP

- Desktop app for Windows and macOS.
- Tauri + Rust shell and backend commands.
- React + TypeScript + TailwindCSS frontend.
- SQLite database with SQLite FTS5 for full-text search.
- FFmpeg-based audio extraction and preprocessing.
- Local transcription through `whisper.cpp`.
- Default transcription model: `large-v3`.
- Default processing mode: High Accuracy.
- Manual transcript review and approval workflow.
- AI summaries through OpenAI or Gemini using approved transcript text only.
- Vietnamese AI output.
- General Markdown notes per video.
- Library, video detail, transcript review, processing queue, search, categories/tags, settings, and export screens.

### Later / Optional

- Linux support.
- Screen recording import.
- AI chat with the full library, unless explicitly pulled into late MVP.
- Sensitive Mode that prevents transcript text from being sent to cloud AI.
- Timestamp-specific notes.
- Transcript highlighting.
- More generated outputs such as action items, FAQ, mindmap, or blog post through a future "Generate more" flow.

## Privacy And Data Handling

- Video files must never be sent to cloud AI providers.
- Audio files must never be sent to cloud AI providers.
- Only transcript text that the user has reviewed and approved may be sent to OpenAI or Gemini.
- Settings must include a privacy control for whether transcript upload to cloud AI is allowed.
- Temporary audio should be deleted after processing when cleanup is enabled.
- API keys must be stored locally using an OS-appropriate secret storage strategy, not committed to source files.

## Processing Pipeline

Expected pipeline:

```text
Import video
-> FFmpeg extract audio
-> Audio preprocessing
-> whisper.cpp local transcription
-> Save draft transcript
-> User reviews transcript
-> User approves transcript
-> Send approved transcript to OpenAI or Gemini
-> Generate summary and metadata
-> Save to SQLite and library files
-> Index searchable text
-> Export on demand
```

Video processing statuses:

- Pending
- Extracting Audio
- Transcribing
- Waiting Review
- Transcript Approved
- Summarizing
- Completed
- Failed

Audio preprocessing requirements:

- Extract audio from video.
- Convert to mono.
- Resample to 16 kHz.
- Normalize volume.
- Split long audio into chunks.
- Use chunk overlap to reduce sentence loss around cut points.

Reference FFmpeg shape:

```bash
ffmpeg -i input.mp4 -vn -ac 1 -ar 16000 -af loudnorm output.wav
```

## Tech Stack

Intended stack:

- Desktop runtime: Tauri.
- Backend/system layer: Rust.
- Frontend: React, TypeScript, TailwindCSS.
- Database: SQLite.
- Full-text search: SQLite FTS5.
- Video/audio processing: FFmpeg.
- Speech-to-text: `whisper.cpp`.
- AI providers: OpenAI and Gemini.
- Export formats: Markdown, DOCX, JSON, SRT, VTT.

Exact versions must be selected during `$vibe-plan` using current official documentation before implementation.

## Commands

The repository is currently a scaffold and does not yet contain executable app code. Intended commands after project setup:

```bash
npm install
npm run dev
npm run build
npm run lint
npm run test
npm run tauri dev
npm run tauri build
cargo test
```

Project-specific commands must be updated here when the Tauri app is created.

## Project Structure

Current repository:

```text
.
├── AGENTS.md
├── README.md
├── SPEC.md
└── tasks/
    ├── plan.md
    └── todo.md
```

Intended application structure:

```text
.
├── src/                         # React application source
│   ├── app/                     # App routing and shell
│   ├── components/              # Reusable UI components
│   ├── features/                # Feature modules by product area
│   ├── lib/                     # Shared frontend utilities
│   └── styles/                  # Tailwind/global styles
├── src-tauri/                   # Tauri and Rust source
│   ├── src/
│   │   ├── commands/            # Tauri command handlers
│   │   ├── db/                  # SQLite schema, migrations, queries
│   │   ├── media/               # FFmpeg, thumbnails, audio processing
│   │   ├── transcription/       # whisper.cpp integration
│   │   ├── ai/                  # OpenAI/Gemini provider abstraction
│   │   ├── export/              # Markdown, DOCX, JSON, SRT, VTT export
│   │   └── queue/               # Processing queue and job state
│   └── tauri.conf.json
├── tests/                       # Unit and integration tests
├── e2e/                         # Browser/Tauri end-to-end tests
├── docs/                        # Product and technical documentation
└── tasks/                       # Plan and live task checklist
```

Intended user library folder:

```text
VideoKnowledgeLibrary/
├── database.sqlite
├── videos/
│   └── <video_id>/
│       ├── original.mp4
│       ├── thumbnail.jpg
│       ├── audio.wav
│       ├── transcript.raw.json
│       ├── transcript.reviewed.json
│       ├── summary.json
│       ├── notes.md
│       ├── subtitle.srt
│       └── subtitle.vtt
├── exports/
│   └── <video_id>/
│       ├── export.md
│       ├── export.docx
│       └── export.json
├── models/
│   └── whisper/
│       └── ggml-large-v3.bin
├── temp/
└── logs/
```

When the user selects link-only storage, the app stores the original path but does not copy the source video into the library.

## Data Model

The planned SQLite schema must include at least:

- `videos`: metadata, source paths, storage mode, duration, language, category, status, timestamps.
- `transcript_segments`: timestamped raw, cleaned, and reviewed text plus confidence/review flags.
- `summaries`: title suggestion, description suggestion, short summary, detailed summary, key points, chapters, provider/model metadata.
- `categories`: editable category catalog.
- `tags`: tag catalog.
- `video_tags`: many-to-many video/tag mapping with source.
- `keywords`: keyword records tied to a video and optionally a transcript segment.
- `video_notes`: general Markdown note for each video.
- FTS tables/indexes for transcript, summary, notes, and keywords.

Default categories:

- Education
- Finance
- Technology
- Business
- Marketing
- Health
- Legal
- Personal Project
- News
- Other

## UI Screens

MVP screens:

- Dashboard: import entry point, quick search, recent videos, queue preview, category overview, recent notes.
- Import Video: file picker, drag/drop, folder import, storage mode, title, description, language, category, processing mode.
- Processing Queue: video jobs, status, progress, current step, retry, cancel, logs.
- Transcript Review: video player, timestamped transcript editor, save, approve transcript, generate summary.
- Video Detail: player, metadata, category, tags, summaries, key points, transcript, chapters, keywords, notes, export.
- Library: grid/list view, filters by category/tag/status, sorting by date/duration/category.
- Search: keyword search, filters, transcript/summary/notes search, timestamped snippets.
- Categories & Tags: view, edit, merge tags, browse related videos.
- Settings: library folder, theme, language, FFmpeg path, whisper.cpp binary path, model path, model, quality mode, chunk length, overlap, AI provider/API keys, token limits, privacy, storage, temp cleanup.

Phase 2 or late-MVP screen:

- AI Chat with Library: Vietnamese answers with cited source video and timestamp.

## Exports

MVP export formats:

- Markdown `.md`
- Word `.docx`
- JSON `.json`
- SRT `.srt`
- VTT `.vtt`

Markdown sections:

```markdown
# Title

## Description
## Metadata
## Short Summary
## Detailed Summary
## Key Points
## Chapters
## Keywords
## Notes
## Transcript
## Subtitle
```

JSON export should include video metadata, summary, notes, transcript segments, category, tags, keywords, chapters, and language.

## Code Style

Use clear module boundaries and typed interfaces between React, Tauri commands, Rust services, and database access. Prefer boring, explicit code over clever abstractions.

TypeScript style example:

```ts
type VideoStatus =
  | "pending"
  | "extracting_audio"
  | "transcribing"
  | "waiting_review"
  | "transcript_approved"
  | "summarizing"
  | "completed"
  | "failed";

export interface VideoListItem {
  id: string;
  title: string;
  durationSeconds: number | null;
  categoryName: string | null;
  tags: string[];
  status: VideoStatus;
  shortSummary: string | null;
}
```

Rust style example:

```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranscriptSegment {
    pub id: String,
    pub video_id: String,
    pub start_time: f64,
    pub end_time: f64,
    pub raw_text: String,
    pub reviewed_text: Option<String>,
    pub needs_review: bool,
}
```

Conventions:

- Use TypeScript strict mode.
- Use Rust `Result` types for fallible operations.
- Keep external process execution wrapped in dedicated Rust modules.
- Keep provider-specific AI code behind an internal provider interface.
- Validate paths, file existence, and user-controlled inputs before processing.
- Store statuses as explicit enums/constants, not scattered string literals.
- Keep UI dense, utilitarian, and suitable for repeated library management work.

## Testing Strategy

Expected test layers:

- Rust unit tests for database operations, path handling, queue state transitions, subtitle generation, export serialization, and provider request shaping.
- TypeScript unit tests for UI state helpers, filters, formatting, and search result presentation.
- Integration tests for import metadata persistence, transcript segment persistence, FTS indexing, and export generation.
- End-to-end tests for import flow, transcript review approval, search result timestamp navigation, settings validation, and export flow.
- Manual verification with long videos before MVP release.

Coverage priorities:

- Privacy boundaries around cloud AI calls.
- Correct handling of large files and temp files.
- Cross-platform path behavior on Windows and macOS.
- Transcript timestamp integrity across chunking and overlap.
- Search result snippets and timestamp linking.
- Export correctness.

## Boundaries

Always:

- Keep transcript accuracy higher priority than speed.
- Use local FFmpeg and local `whisper.cpp` for video/audio transcription.
- Require transcript review/approval before cloud AI summarization.
- Send only approved transcript text to OpenAI/Gemini.
- Preserve source video/audio privacy.
- Keep `SPEC.md`, `tasks/plan.md`, and `tasks/todo.md` current when scope or implementation plan changes.
- Verify behavior with real test, build, runtime, or review evidence before claiming completion.

Ask first:

- Adding a cloud service beyond OpenAI or Gemini.
- Sending anything other than approved transcript text to a cloud provider.
- Moving AI Chat with Library into MVP scope.
- Changing the default transcription model away from `large-v3`.
- Dropping Windows or macOS support.
- Removing any MVP export format.
- Adding heavyweight dependencies or changing the chosen desktop stack.
- Making database schema decisions that are hard to migrate.

Never:

- Upload original video or extracted audio to cloud AI.
- Commit secrets, API keys, model binaries, imported videos, generated temp audio, or user library data.
- Skip transcript review for the default processing path.
- Hide failed processing errors from the user.
- Delete or overwrite original user videos.
- Remove tests or failing checks just to make verification pass.

## Success Criteria

Prototype success:

- User can import one video.
- FFmpeg extracts and preprocesses audio.
- `whisper.cpp` produces timestamped transcript segments.
- User can review and approve transcript text.
- Approved transcript can be summarized through OpenAI or Gemini.
- Result is saved locally in SQLite and visible in the app.

MVP success:

- App runs on Windows and macOS.
- User can import files and folders.
- User can choose copy or link storage per import.
- Processing queue exposes current status, retry, cancel, and logs.
- Transcript review screen supports video seeking by timestamp and saving edits.
- AI output includes Vietnamese short summary, detailed summary, key points, tags, category, keywords, chapters, title suggestion, and description suggestion.
- Library supports grid/list browsing, filtering, sorting, and status visibility.
- Search covers transcript, summary, notes, tags, category, and keywords.
- Search results show matching transcript snippets with timestamps and can open the video at that time.
- User can create searchable general Markdown notes per video.
- User can export Markdown, Word, JSON, SRT, and VTT.
- Settings support library folder, app language (English/Vietnamese), provider/API keys, bundled or user-selected FFmpeg path, bundled or user-selected whisper.cpp path, bundled or user-selected model path, quality mode, privacy, storage, and cleanup controls.
- Video/audio files are not sent to cloud providers.

## Open Questions

- Should AI Chat with Library be included in MVP or deferred to Phase 2?
- Should OpenAI or Gemini be the default provider when both API keys are configured?
- Decision: FFmpeg, `whisper.cpp`, and the default `large-v3` model are bundled into release installers for macOS and Windows so end users do not need to download them separately. User-selected paths remain available for overrides and development.
- What is the minimum supported Windows and macOS version?
- Should API keys be stored through Tauri plugins, OS keychain integration, or encrypted local config?
- Should Word export be required in the first MVP release, or allowed after Markdown/JSON/SRT/VTT?
- What languages besides Vietnamese and auto-detect should be selectable at launch?

## Recommended Phase Order

1. Product and technical architecture confirmation.
2. Desktop foundation.
3. Import and storage.
4. FFmpeg and `whisper.cpp` transcription.
5. Transcript review.
6. AI summary.
7. Library and search.
8. Notes and export.
9. Polish and packaging.
