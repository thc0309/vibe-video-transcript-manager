use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::db::transcripts::TranscriptSegment;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleFiles {
    pub srt_path: PathBuf,
    pub vtt_path: PathBuf,
}

#[derive(Debug)]
pub enum SubtitleError {
    Io(std::io::Error),
}

impl fmt::Display for SubtitleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "subtitle file operation failed: {error}"),
        }
    }
}

impl std::error::Error for SubtitleError {}

impl From<std::io::Error> for SubtitleError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub type SubtitleResult<T> = Result<T, SubtitleError>;

pub fn write_subtitle_files(
    artifact_dir: impl AsRef<Path>,
    segments: &[TranscriptSegment],
) -> SubtitleResult<SubtitleFiles> {
    let artifact_dir = artifact_dir.as_ref();
    fs::create_dir_all(artifact_dir)?;

    let srt_path = artifact_dir.join("transcript.srt");
    let vtt_path = artifact_dir.join("transcript.vtt");

    fs::write(&srt_path, format_srt(segments))?;
    fs::write(&vtt_path, format_vtt(segments))?;

    Ok(SubtitleFiles { srt_path, vtt_path })
}

pub fn format_srt(segments: &[TranscriptSegment]) -> String {
    let mut output = String::new();

    for (index, segment) in segments.iter().enumerate() {
        output.push_str(&(index + 1).to_string());
        output.push('\n');
        output.push_str(&format!(
            "{} --> {}\n",
            format_timestamp(segment.start_time_seconds, ','),
            format_timestamp(segment.end_time_seconds, ',')
        ));
        output.push_str(segment_text(segment));
        output.push_str("\n\n");
    }

    output
}

pub fn format_vtt(segments: &[TranscriptSegment]) -> String {
    let mut output = String::from("WEBVTT\n\n");

    for segment in segments {
        output.push_str(&format!(
            "{} --> {}\n",
            format_timestamp(segment.start_time_seconds, '.'),
            format_timestamp(segment.end_time_seconds, '.')
        ));
        output.push_str(segment_text(segment));
        output.push_str("\n\n");
    }

    output
}

fn segment_text(segment: &TranscriptSegment) -> &str {
    segment
        .reviewed_text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(&segment.raw_text)
}

fn format_timestamp(seconds: f64, millisecond_separator: char) -> String {
    let total_milliseconds = (seconds.max(0.0) * 1000.0).round() as u64;
    let milliseconds = total_milliseconds % 1000;
    let total_seconds = total_milliseconds / 1000;
    let seconds = total_seconds % 60;
    let total_minutes = total_seconds / 60;
    let minutes = total_minutes % 60;
    let hours = total_minutes / 60;

    format!("{hours:02}:{minutes:02}:{seconds:02}{millisecond_separator}{milliseconds:03}")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn segment(index: u32, start: f64, end: f64, text: &str) -> TranscriptSegment {
        TranscriptSegment {
            id: index as i64 + 1,
            video_id: "video_1".to_string(),
            segment_index: index,
            start_time_seconds: start,
            end_time_seconds: end,
            raw_text: text.to_string(),
            reviewed_text: None,
            needs_review: true,
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{name}-{unique_suffix}"
        ))
    }

    #[test]
    fn srt_uses_comma_timestamps_and_sequence_numbers() {
        let output = format_srt(&[segment(0, 0.0, 1.25, "Xin chao")]);

        assert!(output.contains("1\n00:00:00,000 --> 00:00:01,250\nXin chao"));
    }

    #[test]
    fn vtt_has_header_and_dot_timestamps() {
        let output = format_vtt(&[segment(0, 61.0, 62.5, "Xin chao")]);

        assert!(output.starts_with("WEBVTT\n\n"));
        assert!(output.contains("00:01:01.000 --> 00:01:02.500\nXin chao"));
    }

    #[test]
    fn subtitle_files_are_written_to_artifact_folder() {
        let artifact_dir = temp_dir("subtitle-artifacts");

        let files = write_subtitle_files(&artifact_dir, &[segment(0, 0.0, 1.0, "Xin chao")])
            .expect("write subtitles");

        assert_eq!(files.srt_path, artifact_dir.join("transcript.srt"));
        assert_eq!(files.vtt_path, artifact_dir.join("transcript.vtt"));
        assert!(fs::read_to_string(files.srt_path)
            .expect("read srt")
            .contains("Xin chao"));
        assert!(fs::read_to_string(files.vtt_path)
            .expect("read vtt")
            .starts_with("WEBVTT"));

        fs::remove_dir_all(artifact_dir).expect("remove artifact dir");
    }
}
