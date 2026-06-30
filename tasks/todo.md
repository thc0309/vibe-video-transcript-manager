# Todo: Personal Video Knowledge Library

Status: Phases 1-8 implemented; Phase 9 partially complete pending T30/T32 manual review

## Phase 1: Desktop Foundation

- [x] T01: Scaffold Tauri React App
- [x] T02: Add Quality Gates And Test Harnesses
- [x] T03: Implement App Shell And Navigation Skeleton
- [ ] Checkpoint: Foundation reviewed

## Phase 2: Local Storage And Settings

- [x] T04: Create SQLite Schema And Migration Runner
- [x] T05: Implement Library Folder Settings
- [x] T06: Add Tool Path And Privacy Settings
- [ ] Checkpoint: Storage and settings reviewed

## Phase 3: Import And Library Browsing

- [x] T07: Import A Single Video As Linked File
- [x] T08: Add Copy-To-Library Import Mode
- [x] T09: Import Folder And Batch Metadata
- [x] T10: Add Library Views And Filters
- [ ] Checkpoint: Import and library reviewed

## Phase 4: Processing Queue And Local Transcription

- [x] T11: Implement Processing Queue State Machine
- [x] T12: Run FFmpeg Audio Extraction
- [x] T13: Add Audio Chunking With Overlap
- [x] T14: Invoke whisper.cpp And Persist Raw Transcript
- [x] T15: Generate SRT And VTT From Transcript Segments
- [ ] Checkpoint: Local transcription reviewed

## Phase 5: Transcript Review

- [x] T16: Build Transcript Review Screen
- [x] T17: Approve Transcript And Lock Summary Eligibility
- [x] Checkpoint: Review gate verified

## Phase 6: AI Summary And Metadata

- [x] T18: Define AI Output Schema And Prompt Templates
- [x] T19: Implement OpenAI Provider
- [x] T20: Implement Gemini Provider
- [x] T21: Summarize Approved Transcript And Save Metadata
- [x] Checkpoint: AI summary reviewed

## Phase 7: Search, Categories, Tags, Notes

- [x] T22: Index Transcript, Summary, Notes, And Keywords With FTS5
- [x] T23: Build Search Screen With Timestamp Results
- [x] T24: Add General Markdown Notes
- [x] T25: Manage Categories And Tags
- [x] Checkpoint: Retrieval reviewed

## Phase 8: Export

- [x] T26: Export Markdown And JSON
- [x] T27: Export SRT And VTT On Demand
- [x] T28: Export Word DOCX
- [x] Checkpoint: Export reviewed

## Phase 9: Hardening, Packaging, And Release Readiness

- [x] T29: Add Logs, Retry Details, And Cleanup Controls
- [ ] T30: Long Video Performance And Stability Pass
- [x] T31: Package Windows And macOS Builds
- [ ] T32: Pre-MVP Review And Scope Cut
- [ ] Checkpoint: MVP release candidate reviewed

## Approval Gate

- [ ] Human approves `SPEC.md`
- [ ] Human approves `tasks/plan.md`
- [ ] Human resolves required MVP open questions or accepts defaults for T01
