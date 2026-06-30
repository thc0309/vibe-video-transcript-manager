# Implementation Plan: Personal Video Knowledge Library

Status: Implemented through T31 except T30/T32 manual release gates

Spec: [SPEC.md](../SPEC.md)

## Overview

Build a local-first Windows/macOS desktop app for importing videos, transcribing them locally with FFmpeg + `whisper.cpp`, reviewing transcripts, generating Vietnamese AI summaries from approved transcripts, searching the resulting personal knowledge library, and exporting structured artifacts.

This is a plan only. Do not implement product code until this plan is reviewed and approved.

## Source-Checked Stack Baseline

Version choices checked on 2026-06-30:

| Area | Planned choice | Source / rationale |
|------|----------------|--------------------|
| Desktop | Tauri 2.x, `@tauri-apps/cli` 2.11.4, `@tauri-apps/api` 2.11.1 | Tauri v2 docs recommend `create-tauri-app` and `tauri dev`; npm registry reports current package versions. Sources: https://v2.tauri.app/start/create-project/ and https://v2.tauri.app/develop/ |
| Frontend | React 19.2.x | React docs state the latest docs track React 19.2; npm registry reports `react` 19.2.7. Source: https://react.dev/versions |
| Build tool | Vite 8.1.x | Vite docs recommend `npm create vite@latest`; npm registry reports `vite` 8.1.0. Source: https://vite.dev/guide/ |
| Styling | Tailwind CSS 4.3.x with `@tailwindcss/vite` | Tailwind docs recommend the Vite plugin for Vite projects; npm registry reports `tailwindcss` 4.3.2. Source: https://tailwindcss.com/docs |
| TypeScript | TypeScript 6.0.x | npm registry reports `typescript` 6.0.3. TypeScript 6.0 is a transition release toward 7.0, so setup must address deprecation warnings early. Source: https://www.typescriptlang.org/docs/handbook/release-notes/typescript-6-0.html |
| Node.js | Node 24 LTS | Node 26 is Current and enters LTS later; Node 24 is LTS and meets Vite's Node requirement. Sources: https://nodejs.org/en/about/previous-releases and https://vite.dev/guide/ |
| Rust | Rust 1.96.0 stable | Rust latest release page reports stable 1.96.0. Source: https://blog.rust-lang.org/releases/latest/ |
| Database/search | SQLite + FTS5 | SQLite documents FTS5 as the full-text search virtual table module. Source: https://www.sqlite.org/fts5.html |
| Tauri database plugin | Consider `@tauri-apps/plugin-sql` with SQLite feature, or direct Rust `sqlx`/`rusqlite` access | Official Tauri SQL plugin supports SQLite through `sqlx`. Source: https://v2.tauri.app/plugin/sql/ |
| Secret storage | Prefer OS keychain if available; evaluate Tauri Stronghold for encrypted local secrets | Tauri Stronghold is official but password-hash setup adds UX decisions. Source: https://v2.tauri.app/plugin/stronghold/ |
| OpenAI | Responses API with Structured Outputs | OpenAI docs identify Responses API as the forward path and Structured Outputs as schema-constrained output. Sources: https://developers.openai.com/api/docs and https://developers.openai.com/api/docs/guides/structured-outputs |
| Gemini | Gemini API structured output | Gemini docs support JSON schema-style structured output. Source: https://ai.google.dev/gemini-api/docs/structured-output |

## Architecture Decisions

- Use Tauri as the desktop boundary and keep privileged filesystem/process work in Rust commands, not browser code.
- Keep the React app as a dense operational interface: library management, queue status, transcript editing, and search are primary workflows.
- Store canonical app data in SQLite; store generated artifacts in the library folder for backup/export visibility.
- Use FTS5 for MVP keyword search before adding vector/semantic search.
- Treat processing as a resumable queue with explicit persisted states.
- Use local FFmpeg and local `whisper.cpp`; cloud providers only receive approved transcript text.
- Use structured AI output schemas for summaries, tags, chapters, and metadata so provider responses are parseable and testable.
- Keep provider integrations behind a Rust service interface so OpenAI and Gemini can be swapped without changing UI code.
- Treat packaging of FFmpeg, `whisper.cpp`, and the `large-v3` model as an explicit late-phase decision because it affects installer size and platform support.

## Dependency Graph

```text
Toolchain + Tauri scaffold
  -> App shell + routing + settings skeleton
  -> SQLite schema + migrations + repository layer
  -> Library folder + file/path services
  -> Import metadata flow
  -> Processing queue
  -> FFmpeg extraction/preprocessing
  -> whisper.cpp transcription
  -> Transcript review/approval
  -> AI provider abstraction
  -> Summary metadata generation
  -> FTS indexing/search
  -> Notes
  -> Export
  -> Packaging/polish
```

High-risk work should happen early enough to expose blockers: Tauri scaffold, SQLite/FTS5, FFmpeg subprocess execution, `whisper.cpp` invocation, and long-file queue behavior.

## Task List

### Phase 1: Desktop Foundation

## Task T01: Scaffold Tauri React App

**Description:** Create the initial Tauri + React + TypeScript + Vite app using the source-checked stack baseline. Configure Tailwind CSS 4 with the Vite plugin and add baseline scripts.

**Acceptance criteria:**

- [ ] `npm run dev` starts the frontend.
- [ ] `npm run tauri dev` opens the desktop shell.
- [ ] Tailwind styles apply in the first screen.

**Verification:**

- [ ] Run `npm run dev`.
- [ ] Run `npm run tauri dev`.
- [ ] Run `npm run build`.

**Dependencies:** None

**Files likely touched:**

- `package.json`
- `vite.config.ts`
- `src/`
- `src-tauri/`
- `SPEC.md`

**Estimated scope:** M, with generated scaffold files.

## Task T02: Add Quality Gates And Test Harnesses

**Description:** Add linting, formatting, TypeScript checking, Rust tests, frontend unit tests, and a single command surface for local verification.

**Acceptance criteria:**

- [ ] `npm run lint` exists and passes.
- [ ] `npm run test` exists and passes with at least one frontend smoke test.
- [ ] `cargo test` passes inside `src-tauri`.

**Verification:**

- [ ] Run `npm run lint`.
- [ ] Run `npm run test`.
- [ ] Run `cd src-tauri && cargo test`.
- [ ] Run `npm run build`.

**Dependencies:** T01

**Files likely touched:**

- `package.json`
- `vitest.config.ts`
- `src-tauri/Cargo.toml`
- `src/__tests__/`
- `src-tauri/src/`

**Estimated scope:** M

## Task T03: Implement App Shell And Navigation Skeleton

**Description:** Build the initial operational layout with navigation routes for Dashboard, Import, Queue, Library, Search, Categories/Tags, Settings, and placeholder detail/review routes.

**Acceptance criteria:**

- [ ] Desktop app opens directly to Dashboard, not a landing page.
- [ ] Navigation reaches each MVP screen placeholder.
- [ ] Layout remains usable at desktop and tablet-width viewports.

**Verification:**

- [ ] Run `npm run test`.
- [ ] Run `npm run build`.
- [ ] Manual check in `npm run tauri dev`.

**Dependencies:** T01, T02

**Files likely touched:**

- `src/app/`
- `src/components/layout/`
- `src/features/dashboard/`
- `src/styles/`
- `src/main.tsx`

**Estimated scope:** M

### Checkpoint: Foundation

- [ ] Tauri desktop app launches.
- [ ] Frontend and Rust test commands pass.
- [ ] Human reviews stack/version choices before deeper implementation.

### Phase 2: Local Storage And Settings

## Task T04: Create SQLite Schema And Migration Runner

**Description:** Add the initial SQLite schema for videos, transcript segments, summaries, categories, tags, video tags, keywords, notes, and FTS5 indexes.

**Acceptance criteria:**

- [ ] A new local database can be created from migrations.
- [ ] Default categories are seeded once.
- [ ] FTS5 tables are created for transcript, summary, notes, and keywords.

**Verification:**

- [ ] Run Rust migration tests.
- [ ] Run a database smoke test that creates an empty library database.
- [ ] Inspect generated schema with SQLite CLI or test assertions.

**Dependencies:** T02

**Files likely touched:**

- `src-tauri/src/db/`
- `src-tauri/migrations/`
- `src-tauri/src/lib.rs`
- `src-tauri/tests/`
- `SPEC.md`

**Estimated scope:** M

## Task T05: Implement Library Folder Settings

**Description:** Let the user choose a library folder, persist the setting locally, and initialize the expected folder structure.

**Acceptance criteria:**

- [ ] User can select a library folder from Settings.
- [ ] App creates `videos/`, `exports/`, `models/`, `temp/`, and `logs/`.
- [ ] App validates that the selected folder is writable.

**Verification:**

- [ ] Run Rust path/folder tests.
- [ ] Run frontend settings tests.
- [ ] Manual check folder selection in the desktop app.

**Dependencies:** T03, T04

**Files likely touched:**

- `src-tauri/src/settings/`
- `src-tauri/src/storage/`
- `src/features/settings/`
- `src/lib/tauri.ts`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T06: Add Tool Path And Privacy Settings

**Description:** Add Settings sections for FFmpeg path, `whisper.cpp` path, model path, AI provider keys, default provider, cloud transcript permission, storage mode, temp cleanup, chunk length, and overlap.

**Acceptance criteria:**

- [ ] Settings validate required local paths before processing.
- [ ] Privacy toggle controls whether cloud summarization is allowed.
- [ ] API key fields do not expose secrets after save.

**Verification:**

- [ ] Run settings validation tests.
- [ ] Run secret-storage adapter tests or documented stub tests.
- [ ] Manual check Settings save/reload.

**Dependencies:** T05

**Files likely touched:**

- `src-tauri/src/settings/`
- `src-tauri/src/secrets/`
- `src/features/settings/`
- `src/lib/settings.ts`
- `src-tauri/tests/`

**Estimated scope:** M

### Checkpoint: Storage And Settings

- [ ] Database initializes cleanly.
- [ ] Library folder structure is created.
- [ ] Settings persist and validate without processing a video.
- [ ] Human resolves secret-storage approach if OS keychain vs Stronghold is still undecided.

### Phase 3: Import And Library Browsing

## Task T07: Import A Single Video As Linked File

**Description:** Implement the first vertical import path: select one video, store metadata and original path, generate an initial video record, and show it in Library.

**Acceptance criteria:**

- [ ] User can select a supported video file.
- [ ] App stores `storage_mode = link` and original path.
- [ ] Library shows the imported video with Pending status.

**Verification:**

- [ ] Run Rust import metadata tests.
- [ ] Run Library UI tests.
- [ ] Manual import one sample video.

**Dependencies:** T04, T05

**Files likely touched:**

- `src-tauri/src/import/`
- `src-tauri/src/db/videos.rs`
- `src/features/import/`
- `src/features/library/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T08: Add Copy-To-Library Import Mode

**Description:** Add storage mode selection per import and copy selected videos into `videos/<video_id>/original.<ext>` when requested.

**Acceptance criteria:**

- [ ] User can choose link or copy per import.
- [ ] Copy mode creates a per-video folder and copied original file.
- [ ] App never overwrites an existing user file.

**Verification:**

- [ ] Run file-copy tests using temp directories.
- [ ] Manual import one copied sample video.
- [ ] Confirm original source video remains unchanged.

**Dependencies:** T07

**Files likely touched:**

- `src-tauri/src/import/`
- `src-tauri/src/storage/`
- `src/features/import/`
- `src/features/library/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T09: Import Folder And Batch Metadata

**Description:** Add folder import for multiple supported video files, creating one Pending video record per file without starting processing automatically unless explicitly enabled later.

**Acceptance criteria:**

- [ ] User can select a folder and see discovered supported video files.
- [ ] App creates records for each selected file.
- [ ] Unsupported files are skipped with a visible summary.

**Verification:**

- [ ] Run folder discovery tests.
- [ ] Run import UI tests.
- [ ] Manual import a folder with mixed file types.

**Dependencies:** T08

**Files likely touched:**

- `src-tauri/src/import/`
- `src/features/import/`
- `src/features/queue/`
- `src/features/library/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T10: Add Library Views And Filters

**Description:** Build Library grid/list views with category, tag, status filters and date/duration/category sorting.

**Acceptance criteria:**

- [ ] User can switch between grid and table/list views.
- [ ] Filters combine predictably.
- [ ] Empty, loading, and failed states are visible.

**Verification:**

- [ ] Run Library filtering tests.
- [ ] Run `npm run build`.
- [ ] Manual check with seeded/imported videos.

**Dependencies:** T07, T09

**Files likely touched:**

- `src/features/library/`
- `src/features/categories/`
- `src/lib/format.ts`
- `src-tauri/src/db/videos.rs`
- `src-tauri/tests/`

**Estimated scope:** M

### Checkpoint: Import And Library

- [ ] Single-file link import works.
- [ ] Copy import works without altering original files.
- [ ] Folder import creates multiple records.
- [ ] Library browsing is useful before transcription exists.

### Phase 4: Processing Queue And Local Transcription

## Task T11: Implement Processing Queue State Machine

**Description:** Add persisted queue jobs and transitions for Pending, Extracting Audio, Transcribing, Waiting Review, Transcript Approved, Summarizing, Completed, Failed, plus retry/cancel controls.

**Acceptance criteria:**

- [ ] Queue screen shows status, current step, progress placeholder, retry, cancel, and logs entry point.
- [ ] Invalid status transitions are rejected.
- [ ] Failed jobs store an error message.

**Verification:**

- [ ] Run Rust queue state tests.
- [ ] Run Queue UI tests.
- [ ] Manual transition a test job through simulated states.

**Dependencies:** T04, T07

**Files likely touched:**

- `src-tauri/src/queue/`
- `src-tauri/src/db/jobs.rs`
- `src/features/queue/`
- `src/lib/status.ts`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T12: Run FFmpeg Audio Extraction

**Description:** Execute FFmpeg for one queued video to create normalized mono 16 kHz WAV output in the video temp/artifact folder.

**Acceptance criteria:**

- [x] App validates FFmpeg path before execution.
- [x] Successful extraction writes `audio.wav`.
- [x] Failure moves job to Failed with logs.

**Verification:**

- [x] Run Rust command-wrapper tests with a fake FFmpeg binary.
- [ ] Manual check with a short sample video and real FFmpeg.
- [x] Confirm no cloud network call occurs.

**Dependencies:** T06, T11

**Files likely touched:**

- `src-tauri/src/media/ffmpeg.rs`
- `src-tauri/src/queue/`
- `src-tauri/src/logging/`
- `src/features/queue/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T13: Add Audio Chunking With Overlap

**Description:** Split preprocessed audio into chunks using configured chunk length and overlap, preserving enough metadata to reconstruct transcript segment timestamps.

**Acceptance criteria:**

- [x] Chunk metadata records source start/end times.
- [x] Overlap is applied consistently.
- [x] Chunking handles short audio without unnecessary splits.

**Verification:**

- [x] Run chunk boundary unit tests.
- [x] Run temp-file cleanup tests.
- [ ] Manual inspect generated chunk files for a sample video.

**Dependencies:** T12

**Files likely touched:**

- `src-tauri/src/media/chunking.rs`
- `src-tauri/src/media/ffmpeg.rs`
- `src-tauri/src/settings/`
- `src-tauri/tests/`
- `src/features/queue/`

**Estimated scope:** M

## Task T14: Invoke whisper.cpp And Persist Raw Transcript

**Description:** Run configured `whisper.cpp` binary/model against extracted audio or chunks, parse timestamped output, and save raw transcript segments.

**Acceptance criteria:**

- [x] App validates `whisper.cpp` binary and model path.
- [x] Raw transcript segments are persisted with start/end timestamps.
- [x] Job moves to Waiting Review after successful transcription.

**Verification:**

- [x] Run parser tests using fixture output.
- [x] Run command-wrapper tests with a fake whisper binary.
- [ ] Manual check with a short sample video and a small test model.

**Dependencies:** T12, T13

**Files likely touched:**

- `src-tauri/src/transcription/`
- `src-tauri/src/db/transcripts.rs`
- `src-tauri/src/queue/`
- `src/features/queue/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T15: Generate SRT And VTT From Transcript Segments

**Description:** Convert persisted transcript segments into valid SRT and VTT subtitle files for each transcribed video.

**Acceptance criteria:**

- [x] SRT timestamps are valid.
- [x] VTT timestamps are valid and file includes required header.
- [x] Subtitle files are written to the video artifact folder.

**Verification:**

- [x] Run subtitle formatter unit tests.
- [x] Run export artifact tests.
- [ ] Manual open subtitle files in a compatible player.

**Dependencies:** T14

**Files likely touched:**

- `src-tauri/src/subtitles/`
- `src-tauri/src/transcription/`
- `src-tauri/src/storage/`
- `src-tauri/tests/`
- `src/features/video-detail/`

**Estimated scope:** S

### Checkpoint: Local Transcription

- [ ] One imported short video can be processed through Waiting Review.
- [ ] Audio/temp artifacts are created in the expected folder.
- [ ] Raw transcript and subtitle files exist.
- [ ] No video or audio is sent to any cloud provider.

### Phase 5: Transcript Review

## Task T16: Build Transcript Review Screen

**Description:** Add the review view with video player, timestamped transcript segment list/editor, save action, and timestamp seek behavior.

**Acceptance criteria:**

- [ ] User can open a Waiting Review video.
- [ ] Clicking a segment timestamp seeks the video.
- [ ] Edited reviewed text saves without overwriting raw text.

**Verification:**

- [ ] Run transcript editor UI tests.
- [ ] Run transcript persistence tests.
- [ ] Manual edit and save a sample transcript.

**Dependencies:** T14

**Files likely touched:**

- `src/features/transcript-review/`
- `src/features/video-player/`
- `src-tauri/src/db/transcripts.rs`
- `src-tauri/src/commands/transcripts.rs`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T17: Approve Transcript And Lock Summary Eligibility

**Description:** Add transcript approval flow that moves videos to Transcript Approved and gates AI summary generation behind approval and privacy settings.

**Acceptance criteria:**

- [ ] Approve action requires saved reviewed transcript state.
- [ ] Summarization cannot start for unapproved transcripts.
- [ ] Summarization cannot start when cloud transcript upload is disabled.

**Verification:**

- [ ] Run approval state tests.
- [ ] Run frontend action gating tests.
- [ ] Manual attempt to summarize before and after approval.

**Dependencies:** T16, T06

**Files likely touched:**

- `src-tauri/src/queue/`
- `src-tauri/src/db/transcripts.rs`
- `src/features/transcript-review/`
- `src/features/video-detail/`
- `src-tauri/tests/`

**Estimated scope:** M

### Checkpoint: Review Gate

- [ ] A video cannot be summarized until reviewed and approved.
- [ ] Raw, cleaned, and reviewed transcript fields remain distinguishable.
- [ ] Privacy setting blocks cloud summary generation.

### Phase 6: AI Summary And Metadata

## Task T18: Define AI Output Schema And Prompt Templates

**Description:** Define provider-neutral structured output schema and Vietnamese prompt templates for short summary, detailed summary, key points, tags, category, keywords, chapters, title, and description.

**Acceptance criteria:**

- [ ] Schema validates required fields and enum-like category output.
- [ ] Prompt explicitly requires Vietnamese output.
- [ ] Prompt requires source-grounded output from transcript only.

**Verification:**

- [ ] Run schema validation tests.
- [ ] Review prompt fixtures.
- [ ] Confirm no video/audio fields are included in request payload models.

**Dependencies:** T17

**Files likely touched:**

- `src-tauri/src/ai/schema.rs`
- `src-tauri/src/ai/prompts.rs`
- `src-tauri/src/db/summaries.rs`
- `src-tauri/tests/`
- `docs/ai-prompts.md`

**Estimated scope:** M

## Task T19: Implement OpenAI Provider

**Description:** Add OpenAI Responses API integration using structured outputs, sending only approved transcript text and storing provider/model metadata.

**Acceptance criteria:**

- [ ] Provider builds a request from approved transcript text only.
- [ ] Structured response is parsed and validated.
- [ ] API errors move the job to Failed with useful logs.

**Verification:**

- [ ] Run provider request-shape tests with fixtures.
- [ ] Run parser tests with fixture responses.
- [ ] Optional manual test with a real OpenAI key.

**Dependencies:** T18

**Files likely touched:**

- `src-tauri/src/ai/openai.rs`
- `src-tauri/src/ai/mod.rs`
- `src-tauri/src/settings/`
- `src-tauri/src/queue/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T20: Implement Gemini Provider

**Description:** Add Gemini API integration using structured output mode, matching the same internal summary schema used by OpenAI.

**Acceptance criteria:**

- [ ] Provider builds a request from approved transcript text only.
- [ ] Structured response maps into the same internal schema.
- [ ] Provider can be selected from Settings.

**Verification:**

- [ ] Run provider request-shape tests with fixtures.
- [ ] Run parser tests with fixture responses.
- [ ] Optional manual test with a real Gemini key.

**Dependencies:** T18

**Files likely touched:**

- `src-tauri/src/ai/gemini.rs`
- `src-tauri/src/ai/mod.rs`
- `src-tauri/src/settings/`
- `src/features/settings/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T21: Summarize Approved Transcript And Save Metadata

**Description:** Connect queue action to selected AI provider, save summaries/metadata, update category/tags/keywords/chapters, and move video to Completed.

**Acceptance criteria:**

- [ ] User can generate summary for an approved transcript.
- [ ] Summary data appears in Video Detail.
- [ ] Categories, tags, and keywords are persisted and editable later.

**Verification:**

- [ ] Run summary persistence tests.
- [ ] Run queue integration tests with fake provider.
- [ ] Manual generate summary using fake or real provider.

**Dependencies:** T19 or T20, T17

**Files likely touched:**

- `src-tauri/src/queue/`
- `src-tauri/src/db/summaries.rs`
- `src-tauri/src/db/tags.rs`
- `src/features/video-detail/`
- `src-tauri/tests/`

**Estimated scope:** M

### Checkpoint: AI Summary

- [ ] Approved transcript can generate Vietnamese structured summary.
- [ ] Provider request tests prove only transcript text is sent.
- [ ] Video Detail displays AI output.
- [ ] Human chooses whether one or both providers are required before MVP cut.

### Phase 7: Search, Categories, Tags, Notes

## Task T22: Index Transcript, Summary, Notes, And Keywords With FTS5

**Description:** Populate and refresh FTS5 tables when transcript, summary, notes, or keyword content changes.

**Acceptance criteria:**

- [ ] Transcript segments are searchable.
- [ ] Summary and notes are searchable.
- [ ] Re-indexing does not duplicate stale records.

**Verification:**

- [ ] Run FTS indexing tests.
- [ ] Run update/delete consistency tests.
- [ ] Manual query known transcript words.

**Dependencies:** T14, T21

**Files likely touched:**

- `src-tauri/src/search/`
- `src-tauri/src/db/fts.rs`
- `src-tauri/src/db/transcripts.rs`
- `src-tauri/src/db/summaries.rs`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T23: Build Search Screen With Timestamp Results

**Description:** Implement keyword search with filters for category, tag, date, transcript, notes, and summary. Show timestamped snippets and open video at the matching segment.

**Acceptance criteria:**

- [ ] Search returns relevant videos and segment snippets.
- [ ] Filters narrow results correctly.
- [ ] Clicking a timestamp opens the video at that time.

**Verification:**

- [ ] Run search query tests.
- [ ] Run Search UI tests.
- [ ] Manual search sample transcript content and open timestamp.

**Dependencies:** T22, T16

**Files likely touched:**

- `src-tauri/src/search/`
- `src/features/search/`
- `src/features/video-player/`
- `src/lib/search.ts`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T24: Add General Markdown Notes

**Description:** Add a general Markdown note editor per video, persist notes, index them for search, and show recent notes on Dashboard.

**Acceptance criteria:**

- [ ] User can create/edit one general note per video.
- [ ] Notes are included in search.
- [ ] Dashboard shows recent notes.

**Verification:**

- [ ] Run notes persistence tests.
- [ ] Run FTS note indexing tests.
- [ ] Manual create note and search its content.

**Dependencies:** T22

**Files likely touched:**

- `src-tauri/src/db/notes.rs`
- `src/features/notes/`
- `src/features/video-detail/`
- `src/features/dashboard/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T25: Manage Categories And Tags

**Description:** Build Categories & Tags screen for viewing, editing, merging tags, and browsing videos by category/tag.

**Acceptance criteria:**

- [ ] User can edit category/tag names.
- [ ] User can merge duplicate tags.
- [ ] Related videos update after edits.

**Verification:**

- [ ] Run category/tag repository tests.
- [ ] Run merge behavior tests.
- [ ] Manual edit and merge tags.

**Dependencies:** T10, T21

**Files likely touched:**

- `src-tauri/src/db/categories.rs`
- `src-tauri/src/db/tags.rs`
- `src/features/categories/`
- `src/features/library/`
- `src-tauri/tests/`

**Estimated scope:** M

### Checkpoint: Retrieval

- [ ] User can find videos by transcript, summary, notes, tag, category, or keyword.
- [ ] Timestamp search result navigation works.
- [ ] Category/tag maintenance is usable.

### Phase 8: Export

## Task T26: Export Markdown And JSON

**Description:** Export complete video knowledge artifacts to Markdown and JSON using the SPEC-defined sections/schema.

**Acceptance criteria:**

- [ ] Markdown export includes metadata, summaries, chapters, keywords, notes, transcript, and subtitle references.
- [ ] JSON export includes video, summary, notes, transcript, category, tags, keywords, chapters, and language.
- [ ] Exports are written under `exports/<video_id>/`.

**Verification:**

- [ ] Run Markdown snapshot tests.
- [ ] Run JSON schema tests.
- [ ] Manual export one completed video.

**Dependencies:** T21, T24

**Files likely touched:**

- `src-tauri/src/export/markdown.rs`
- `src-tauri/src/export/json.rs`
- `src/features/video-detail/export/`
- `src-tauri/tests/`
- `docs/export-formats.md`

**Estimated scope:** M

## Task T27: Export SRT And VTT On Demand

**Description:** Expose subtitle export/download actions for existing generated SRT/VTT files and regenerate them from reviewed transcript when needed.

**Acceptance criteria:**

- [ ] User can export SRT and VTT from Video Detail.
- [ ] Exports use reviewed text when available.
- [ ] Missing subtitle files can be regenerated.

**Verification:**

- [ ] Run subtitle regeneration tests.
- [ ] Manual export and inspect SRT/VTT.
- [ ] Run `npm run build`.

**Dependencies:** T15, T16

**Files likely touched:**

- `src-tauri/src/export/subtitles.rs`
- `src-tauri/src/subtitles/`
- `src/features/video-detail/export/`
- `src-tauri/tests/`
- `docs/export-formats.md`

**Estimated scope:** S

## Task T28: Export Word DOCX

**Description:** Export the same core content as Markdown into a formatted DOCX with headings, bullet lists, chapter table, and transcript timestamp table.

**Acceptance criteria:**

- [ ] DOCX opens in Word-compatible viewers.
- [ ] Headings, key points, chapters, and transcript tables are readable.
- [ ] Export content matches Markdown/JSON source data.

**Verification:**

- [ ] Run DOCX structure tests where feasible.
- [ ] Manual open generated DOCX.
- [ ] Compare exported section counts against Markdown export.

**Dependencies:** T26

**Files likely touched:**

- `src-tauri/src/export/docx.rs`
- `src-tauri/src/export/mod.rs`
- `src/features/video-detail/export/`
- `src-tauri/tests/`
- `docs/export-formats.md`

**Estimated scope:** M

### Checkpoint: Export

- [ ] Markdown, JSON, SRT, VTT, and DOCX export paths exist.
- [ ] Exported content uses reviewed transcript where available.
- [ ] Human reviews whether DOCX quality is acceptable for MVP.

### Phase 9: Hardening, Packaging, And Release Readiness

## Task T29: Add Logs, Retry Details, And Cleanup Controls

**Description:** Improve operational reliability by surfacing logs, retrying failed jobs, and cleaning temp audio/chunks according to settings.

**Acceptance criteria:**

- [ ] Failed jobs expose readable logs.
- [ ] Retry restarts at the correct step without corrupting prior artifacts.
- [ ] Cleanup removes temp files without deleting originals or final artifacts.

**Verification:**

- [ ] Run retry/cleanup tests.
- [ ] Manual induce FFmpeg failure and retry.
- [ ] Confirm original video remains untouched.

**Dependencies:** T11, T12, T14, T21

**Files likely touched:**

- `src-tauri/src/logging/`
- `src-tauri/src/queue/`
- `src-tauri/src/storage/cleanup.rs`
- `src/features/queue/`
- `src-tauri/tests/`

**Estimated scope:** M

## Task T30: Long Video Performance And Stability Pass

**Description:** Validate 1-2 hour video handling, temp storage behavior, queue resumability, and UI responsiveness with realistic file sizes.

**Acceptance criteria:**

- [ ] Processing does not block the UI.
- [ ] Temp files stay inside configured temp/library folders.
- [ ] Queue status remains accurate during long-running processing.

**Verification:**

- [ ] Manual run with a 1-2 hour sample video.
- [ ] Capture processing duration, temp disk usage, and failures.
- [ ] Run regression test suite after fixes.

**Dependencies:** T14, T21, T29

**Files likely touched:**

- `src-tauri/src/queue/`
- `src-tauri/src/media/`
- `src/features/queue/`
- `docs/performance-notes.md`
- `tasks/plan.md`

**Estimated scope:** M

## Task T31: Package Windows And macOS Builds

**Description:** Configure Tauri build profiles and document packaging expectations for Windows and macOS, including how FFmpeg, `whisper.cpp`, and model files are handled.

**Acceptance criteria:**

- [ ] `npm run tauri build` produces a macOS bundle on macOS.
- [ ] Windows build process is documented and runnable on a Windows machine/CI later.
- [ ] Bundled build profile includes FFmpeg, `whisper.cpp`, and `ggml-large-v3.bin` from release asset folders.
- [ ] Packaging decision for binaries/models is documented: release installers bundle them by default; user-selected paths remain as overrides.

**Verification:**

- [ ] Run `npm run tauri build` on macOS.
- [ ] Inspect bundle output.
- [ ] Review Windows packaging docs or CI plan.

**Dependencies:** T29, T30

**Files likely touched:**

- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.toml`
- `package.json`
- `docs/packaging.md`
- `tasks/plan.md`

**Estimated scope:** M

## Task T32: Pre-MVP Review And Scope Cut

**Description:** Review correctness, privacy, security, testing, and remaining open questions before declaring MVP implementation complete.

**Acceptance criteria:**

- [ ] All MVP success criteria in `SPEC.md` are checked.
- [ ] Known risks and unresolved questions are documented.
- [ ] Release decision is GO/NO-GO with rollback/cleanup notes.

**Verification:**

- [ ] Run `npm run lint`.
- [ ] Run `npm run test`.
- [ ] Run `npm run build`.
- [ ] Run `cd src-tauri && cargo test`.
- [ ] Run `npm run tauri build`.
- [ ] Perform manual smoke test: import -> transcribe -> review -> summarize -> search -> export.

**Dependencies:** T01-T31

**Files likely touched:**

- `tasks/todo.md`
- `tasks/plan.md`
- `SPEC.md`
- `docs/release-checklist.md`
- test evidence files if added

**Estimated scope:** M

### Checkpoint: MVP Release Candidate

- [ ] Import, transcription, review, summary, search, notes, and export work end to end.
- [ ] Privacy guarantees are verified with tests/review.
- [ ] Packaging path is documented and at least macOS build is produced locally.

## Risks And Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| `whisper.cpp large-v3` is slow on weaker machines | High | Make processing queue resumable; support smaller test model for development; keep High Accuracy as default but expose quality mode. |
| FFmpeg/whisper/model packaging makes installer huge | High | Decide packaging late after prototype; support user-configured paths first; document sidecar/bundled tradeoff. |
| Transcript timestamps drift after chunking | High | Add unit tests for chunk offsets and overlap; verify SRT/VTT against sample files. |
| Cloud AI hallucinates metadata | Medium | Use strict prompts, structured outputs, and "from transcript only" instructions; keep user-editable metadata. |
| API key storage is mishandled | High | Evaluate OS keychain vs Tauri Stronghold before implementation; never store keys in plaintext project files. |
| SQLite FTS indexing gets stale | Medium | Centralize indexing updates and test create/update/delete paths. |
| Long video temp files fill disk | High | Track temp disk usage, cleanup settings, and per-video artifact folders; test with 1-2 hour video. |
| Windows/macOS path differences break import | Medium | Use Rust path APIs and temp-dir tests; include manual Windows validation before release. |
| Linked original video is moved/deleted | Medium | Detect missing linked files and show repair/relink UI later if needed. |
| DOCX export quality takes longer than expected | Medium | Keep Markdown/JSON/SRT/VTT as first export milestone; treat DOCX as separate task with manual verification. |

## Open Questions For Human Review

- Should AI Chat with Library be included in MVP or deferred to Phase 2?
- Should OpenAI or Gemini be the default provider when both keys exist?
- Should MVP require both OpenAI and Gemini, or one provider first and the second immediately after?
- Decision: FFmpeg, `whisper.cpp`, and `large-v3` are bundled into macOS/Windows release installers; user-selected paths remain available as overrides.
- What minimum Windows and macOS versions should be supported?
- Should secret storage use OS keychain integration or Tauri Stronghold?
- Is DOCX export mandatory for the first MVP release, or can it follow Markdown/JSON/SRT/VTT?
- Should supported languages at launch be Vietnamese + Auto Detect only?

## Parallelization Opportunities

- After T04, UI placeholders and database repository tests can proceed in parallel if interfaces are documented first.
- After T18, OpenAI and Gemini providers can be implemented independently against the shared schema.
- After T21, Search, Notes, Categories/Tags, and Export can partially proceed in parallel.
- Packaging and long-video performance must wait until the processing pipeline is stable.

## Human Approval Gate

Before running `$vibe-build`, confirm:

- [ ] The task order is acceptable.
- [ ] The stack baseline is acceptable.
- [ ] MVP includes or excludes AI Chat with Library.
- [ ] Default provider and provider count for MVP are decided.
- [ ] Binary/model packaging direction is decided enough for early tasks.
