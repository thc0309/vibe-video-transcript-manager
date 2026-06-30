use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::media::ffmpeg::{extract_wav_segment, FfmpegError};
use crate::media::wav::{duration_seconds as wav_duration_seconds, WavError};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioChunk {
    pub index: u32,
    pub path: PathBuf,
    pub source_start_seconds: f64,
    pub source_end_seconds: f64,
}

#[derive(Debug)]
pub enum ChunkingError {
    InvalidWindow,
    Io(std::io::Error),
    Wav(WavError),
    Ffmpeg(FfmpegError),
    Json(serde_json::Error),
}

impl fmt::Display for ChunkingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWindow => {
                write!(formatter, "chunk overlap must be shorter than chunk length")
            }
            Self::Io(error) => write!(formatter, "audio chunk file operation failed: {error}"),
            Self::Wav(error) => write!(formatter, "audio duration inspection failed: {error}"),
            Self::Ffmpeg(error) => write!(formatter, "audio chunk extraction failed: {error}"),
            Self::Json(error) => write!(
                formatter,
                "audio chunk metadata serialization failed: {error}"
            ),
        }
    }
}

impl std::error::Error for ChunkingError {}

impl From<std::io::Error> for ChunkingError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<WavError> for ChunkingError {
    fn from(error: WavError) -> Self {
        Self::Wav(error)
    }
}

impl From<FfmpegError> for ChunkingError {
    fn from(error: FfmpegError) -> Self {
        Self::Ffmpeg(error)
    }
}

impl From<serde_json::Error> for ChunkingError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub type ChunkingResult<T> = Result<T, ChunkingError>;

pub fn create_audio_chunks(
    ffmpeg_path: impl AsRef<Path>,
    audio_path: impl AsRef<Path>,
    chunks_dir: impl AsRef<Path>,
    chunk_length_seconds: u32,
    chunk_overlap_seconds: u32,
) -> ChunkingResult<Vec<AudioChunk>> {
    let ffmpeg_path = ffmpeg_path.as_ref();
    let audio_path = audio_path.as_ref();
    let chunks_dir = chunks_dir.as_ref();
    let duration = wav_duration_seconds(audio_path)?;
    let windows = plan_chunk_windows(duration, chunk_length_seconds, chunk_overlap_seconds)?;

    fs::create_dir_all(chunks_dir)?;

    let mut chunks = Vec::new();
    for (index, start, end) in windows {
        let path = chunks_dir.join(format!("chunk_{index:04}.wav"));

        if start == 0.0 && end >= duration {
            fs::copy(audio_path, &path)?;
        } else {
            extract_wav_segment(ffmpeg_path, audio_path, start, end - start, &path)?;
        }

        chunks.push(AudioChunk {
            index,
            path,
            source_start_seconds: start,
            source_end_seconds: end,
        });
    }

    fs::write(
        chunks_dir.join("chunks.json"),
        serde_json::to_vec_pretty(&chunks)?,
    )?;

    Ok(chunks)
}

pub fn plan_chunk_windows(
    duration_seconds: f64,
    chunk_length_seconds: u32,
    chunk_overlap_seconds: u32,
) -> ChunkingResult<Vec<(u32, f64, f64)>> {
    if chunk_length_seconds == 0 || chunk_overlap_seconds >= chunk_length_seconds {
        return Err(ChunkingError::InvalidWindow);
    }

    let duration_seconds = duration_seconds.max(0.0);
    let chunk_length_seconds = chunk_length_seconds as f64;
    let step_seconds = (chunk_length_seconds as u32 - chunk_overlap_seconds) as f64;

    if duration_seconds <= chunk_length_seconds {
        return Ok(vec![(0, 0.0, duration_seconds)]);
    }

    let mut windows = Vec::new();
    let mut start = 0.0;
    let mut index = 0u32;

    while start < duration_seconds {
        let end = (start + chunk_length_seconds).min(duration_seconds);
        windows.push((index, start, end));

        if end >= duration_seconds {
            break;
        }

        start += step_seconds;
        index += 1;
    }

    Ok(windows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_windows_apply_overlap() {
        let windows = plan_chunk_windows(125.0, 60, 10).expect("plan chunks");

        assert_eq!(
            windows,
            vec![(0, 0.0, 60.0), (1, 50.0, 110.0), (2, 100.0, 125.0)]
        );
    }

    #[test]
    fn short_audio_uses_single_chunk() {
        let windows = plan_chunk_windows(8.5, 60, 10).expect("plan chunks");

        assert_eq!(windows, vec![(0, 0.0, 8.5)]);
    }

    #[test]
    fn overlap_must_be_shorter_than_length() {
        let error = plan_chunk_windows(120.0, 60, 60).expect_err("reject invalid window");

        assert!(matches!(error, ChunkingError::InvalidWindow));
    }
}
