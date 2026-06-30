use std::fmt;
use std::path::{Path, PathBuf};

use crate::process::hidden_command;

#[derive(Debug, Clone, PartialEq)]
pub struct WhisperSegment {
    pub start_time_seconds: f64,
    pub end_time_seconds: f64,
    pub text: String,
}

#[derive(Debug)]
pub enum WhisperError {
    MissingBinary(PathBuf),
    MissingModel(PathBuf),
    MissingAudio(PathBuf),
    Io(std::io::Error),
    CommandFailed { status: String, output: String },
    ParseFailed(String),
}

impl fmt::Display for WhisperError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingBinary(path) => {
                write!(
                    formatter,
                    "whisper.cpp binary is missing: {}",
                    path.display()
                )
            }
            Self::MissingModel(path) => {
                write!(formatter, "Whisper model is missing: {}", path.display())
            }
            Self::MissingAudio(path) => {
                write!(formatter, "audio chunk is missing: {}", path.display())
            }
            Self::Io(error) => write!(formatter, "whisper.cpp command failed: {error}"),
            Self::CommandFailed { status, output } => {
                write!(formatter, "whisper.cpp exited with {status}: {output}")
            }
            Self::ParseFailed(output) => write!(
                formatter,
                "whisper.cpp produced no timestamped transcript: {output}"
            ),
        }
    }
}

impl std::error::Error for WhisperError {}

impl From<std::io::Error> for WhisperError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub type WhisperResult<T> = Result<T, WhisperError>;

pub fn transcribe_audio(
    whisper_path: impl AsRef<Path>,
    model_path: impl AsRef<Path>,
    audio_path: impl AsRef<Path>,
) -> WhisperResult<(Vec<WhisperSegment>, String)> {
    let whisper_path = whisper_path.as_ref();
    let model_path = model_path.as_ref();
    let audio_path = audio_path.as_ref();

    validate_inputs(whisper_path, model_path, audio_path)?;

    let mut command = hidden_command(whisper_path);
    configure_runtime_directory(&mut command, whisper_path);

    let output = command
        .arg("-m")
        .arg(model_path)
        .arg("-f")
        .arg(audio_path)
        .arg("-l")
        .arg("auto")
        .arg("-t")
        .arg(whisper_thread_count().to_string())
        .arg("-osrt")
        .output()?;
    let combined_output = combined_output(&output.stdout, &output.stderr);

    if !output.status.success() {
        return Err(WhisperError::CommandFailed {
            status: output.status.to_string(),
            output: combined_output,
        });
    }

    let segments = parse_timestamped_output(&combined_output);

    if segments.is_empty() {
        return Err(WhisperError::ParseFailed(combined_output));
    }

    Ok((segments, combined_output))
}

pub fn parse_timestamped_output(output: &str) -> Vec<WhisperSegment> {
    output.lines().filter_map(parse_timestamped_line).collect()
}

fn validate_inputs(whisper_path: &Path, model_path: &Path, audio_path: &Path) -> WhisperResult<()> {
    if !whisper_path.is_file() {
        return Err(WhisperError::MissingBinary(whisper_path.to_path_buf()));
    }

    if !model_path.is_file() {
        return Err(WhisperError::MissingModel(model_path.to_path_buf()));
    }

    if !audio_path.is_file() {
        return Err(WhisperError::MissingAudio(audio_path.to_path_buf()));
    }

    Ok(())
}

fn configure_runtime_directory(command: &mut std::process::Command, whisper_path: &Path) {
    if let Some(parent) = whisper_path.parent() {
        let bundled_runtime_dir = parent.join("binaries");

        if bundled_runtime_dir.is_dir() {
            command.current_dir(bundled_runtime_dir);
        }
    }
}

fn whisper_thread_count() -> usize {
    let available_threads = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(4);

    bounded_thread_count(available_threads)
}

fn bounded_thread_count(available_threads: usize) -> usize {
    available_threads.clamp(1, 16)
}

fn parse_timestamped_line(line: &str) -> Option<WhisperSegment> {
    let line = line.trim();
    let close = line.find(']')?;
    let timestamp = line.strip_prefix('[')?.get(..close - 1)?.trim();
    let (start, end) = timestamp.split_once("-->")?;
    let text = line.get(close + 1..)?.trim();

    if text.is_empty() {
        return None;
    }

    Some(WhisperSegment {
        start_time_seconds: parse_timestamp(start.trim())?,
        end_time_seconds: parse_timestamp(end.trim())?,
        text: text.to_string(),
    })
}

fn parse_timestamp(timestamp: &str) -> Option<f64> {
    let parts = timestamp.split(':').collect::<Vec<_>>();

    match parts.as_slice() {
        [hours, minutes, seconds] => {
            let hours = hours.parse::<f64>().ok()?;
            let minutes = minutes.parse::<f64>().ok()?;
            let seconds = seconds.parse::<f64>().ok()?;

            Some(hours * 3600.0 + minutes * 60.0 + seconds)
        }
        [minutes, seconds] => {
            let minutes = minutes.parse::<f64>().ok()?;
            let seconds = seconds.parse::<f64>().ok()?;

            Some(minutes * 60.0 + seconds)
        }
        _ => None,
    }
}

fn combined_output(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);
    format!("{stdout}{stderr}").trim().to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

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
    fn parser_reads_whisper_timestamp_lines() {
        let segments = parse_timestamped_output(
            "[00:00:00.000 --> 00:00:01.250] Xin chao\n[00:00:01.250 --> 00:00:02.500] The gioi",
        );

        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].start_time_seconds, 0.0);
        assert_eq!(segments[0].end_time_seconds, 1.25);
        assert_eq!(segments[1].text, "The gioi");
    }

    #[test]
    fn whisper_thread_count_uses_available_cpu_with_upper_bound() {
        assert_eq!(bounded_thread_count(1), 1);
        assert_eq!(bounded_thread_count(8), 8);
        assert_eq!(bounded_thread_count(32), 16);
    }

    #[test]
    #[cfg(unix)]
    fn command_wrapper_parses_fake_whisper_output() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("fake-whisper");
        fs::create_dir_all(&dir).expect("create temp dir");
        let whisper_path = dir.join("whisper-cli");
        let model_path = dir.join("model.bin");
        let audio_path = dir.join("chunk.wav");

        fs::write(
            &whisper_path,
            "#!/bin/sh\necho '[00:00:00.000 --> 00:00:01.000] fake transcript'\n",
        )
        .expect("write fake whisper");
        fs::set_permissions(&whisper_path, fs::Permissions::from_mode(0o755))
            .expect("mark fake whisper executable");
        fs::write(&model_path, b"model").expect("write model");
        fs::write(&audio_path, b"audio").expect("write audio");

        let (segments, output) =
            transcribe_audio(&whisper_path, &model_path, &audio_path).expect("transcribe");

        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, "fake transcript");
        assert!(output.contains("fake transcript"));

        fs::remove_dir_all(dir).expect("remove temp dir");
    }
}
