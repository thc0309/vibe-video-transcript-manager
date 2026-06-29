# Todo: Personal Video Knowledge Library

Status: Draft plan awaiting human approval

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
- [ ] T12: Run FFmpeg Audio Extraction
- [ ] T13: Add Audio Chunking With Overlap
- [ ] T14: Invoke whisper.cpp And Persist Raw Transcript
- [ ] T15: Generate SRT And VTT From Transcript Segments
- [ ] Checkpoint: Local transcription reviewed

## Phase 5: Transcript Review

- [ ] T16: Build Transcript Review Screen
- [ ] T17: Approve Transcript And Lock Summary Eligibility
- [ ] Checkpoint: Review gate verified

## Phase 6: AI Summary And Metadata

- [ ] T18: Define AI Output Schema And Prompt Templates
- [ ] T19: Implement OpenAI Provider
- [ ] T20: Implement Gemini Provider
- [ ] T21: Summarize Approved Transcript And Save Metadata
- [ ] Checkpoint: AI summary reviewed

## Phase 7: Search, Categories, Tags, Notes

- [ ] T22: Index Transcript, Summary, Notes, And Keywords With FTS5
- [ ] T23: Build Search Screen With Timestamp Results
- [ ] T24: Add General Markdown Notes
- [ ] T25: Manage Categories And Tags
- [ ] Checkpoint: Retrieval reviewed

## Phase 8: Export

- [ ] T26: Export Markdown And JSON
- [ ] T27: Export SRT And VTT On Demand
- [ ] T28: Export Word DOCX
- [ ] Checkpoint: Export reviewed

## Phase 9: Hardening, Packaging, And Release Readiness

- [ ] T29: Add Logs, Retry Details, And Cleanup Controls
- [ ] T30: Long Video Performance And Stability Pass
- [ ] T31: Package Windows And macOS Builds
- [ ] T32: Pre-MVP Review And Scope Cut
- [ ] Checkpoint: MVP release candidate reviewed

## Approval Gate

- [ ] Human approves `SPEC.md`
- [ ] Human approves `tasks/plan.md`
- [ ] Human resolves required MVP open questions or accepts defaults for T01
