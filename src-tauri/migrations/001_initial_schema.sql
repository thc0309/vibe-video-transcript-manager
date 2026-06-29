CREATE TABLE IF NOT EXISTS categories (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  color TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS videos (
  id TEXT PRIMARY KEY,
  title TEXT,
  description TEXT,
  source_path TEXT NOT NULL,
  library_path TEXT,
  storage_mode TEXT NOT NULL CHECK (storage_mode IN ('linked', 'copied')),
  duration_seconds REAL CHECK (duration_seconds IS NULL OR duration_seconds >= 0),
  language TEXT,
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  status TEXT NOT NULL CHECK (
    status IN (
      'pending',
      'extracting_audio',
      'chunking_audio',
      'transcribing',
      'transcript_draft',
      'transcript_approved',
      'summarizing',
      'completed',
      'failed'
    )
  ),
  imported_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS transcript_segments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  video_id TEXT NOT NULL REFERENCES videos(id) ON DELETE CASCADE,
  segment_index INTEGER NOT NULL,
  start_time_seconds REAL NOT NULL CHECK (start_time_seconds >= 0),
  end_time_seconds REAL NOT NULL CHECK (end_time_seconds >= start_time_seconds),
  raw_text TEXT NOT NULL,
  cleaned_text TEXT,
  reviewed_text TEXT,
  confidence REAL CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 1)),
  needs_review INTEGER NOT NULL DEFAULT 1 CHECK (needs_review IN (0, 1)),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(video_id, segment_index)
);

CREATE TABLE IF NOT EXISTS summaries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  video_id TEXT NOT NULL UNIQUE REFERENCES videos(id) ON DELETE CASCADE,
  title_suggestion TEXT,
  description_suggestion TEXT,
  short_summary TEXT,
  detailed_summary TEXT,
  key_points_json TEXT NOT NULL DEFAULT '[]',
  chapters_json TEXT NOT NULL DEFAULT '[]',
  provider TEXT,
  model TEXT,
  prompt_version TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS tags (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS video_tags (
  video_id TEXT NOT NULL REFERENCES videos(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  source TEXT NOT NULL DEFAULT 'user' CHECK (source IN ('user', 'ai')),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (video_id, tag_id)
);

CREATE TABLE IF NOT EXISTS keywords (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  video_id TEXT NOT NULL REFERENCES videos(id) ON DELETE CASCADE,
  transcript_segment_id INTEGER REFERENCES transcript_segments(id) ON DELETE SET NULL,
  keyword TEXT NOT NULL,
  source TEXT NOT NULL DEFAULT 'ai' CHECK (source IN ('user', 'ai')),
  confidence REAL CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 1)),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(video_id, transcript_segment_id, keyword)
);

CREATE TABLE IF NOT EXISTS video_notes (
  video_id TEXT PRIMARY KEY REFERENCES videos(id) ON DELETE CASCADE,
  markdown TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_videos_status ON videos(status);
CREATE INDEX IF NOT EXISTS idx_videos_category_id ON videos(category_id);
CREATE INDEX IF NOT EXISTS idx_segments_video_time
  ON transcript_segments(video_id, start_time_seconds, end_time_seconds);
CREATE INDEX IF NOT EXISTS idx_keywords_video_id ON keywords(video_id);

CREATE VIRTUAL TABLE IF NOT EXISTS transcript_segments_fts
  USING fts5(video_id UNINDEXED, raw_text, cleaned_text, reviewed_text);

CREATE VIRTUAL TABLE IF NOT EXISTS summaries_fts
  USING fts5(video_id UNINDEXED, title_suggestion, description_suggestion, short_summary, detailed_summary, key_points, chapters);

CREATE VIRTUAL TABLE IF NOT EXISTS video_notes_fts
  USING fts5(video_id UNINDEXED, markdown);

CREATE VIRTUAL TABLE IF NOT EXISTS keywords_fts
  USING fts5(video_id UNINDEXED, keyword);

INSERT OR IGNORE INTO categories (name) VALUES
  ('Education'),
  ('Finance'),
  ('Technology'),
  ('Business'),
  ('Marketing'),
  ('Health'),
  ('Legal'),
  ('Personal Project'),
  ('News'),
  ('Other');
