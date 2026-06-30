use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::process::hidden_command;

#[derive(Debug)]
pub enum FfmpegError {
    MissingBinary(PathBuf),
    MissingInput(PathBuf),
    Io(std::io::Error),
    CommandFailed { status: String, output: String },
}

impl fmt::Display for FfmpegError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingBinary(path) => {
                write!(formatter, "FFmpeg binary is missing: {}", path.display())
            }
            Self::MissingInput(path) => {
                write!(formatter, "input media file is missing: {}", path.display())
            }
            Self::Io(error) => write!(formatter, "FFmpeg file operation failed: {error}"),
            Self::CommandFailed { status, output } => {
                write!(formatter, "FFmpeg exited with {status}: {output}")
            }
        }
    }
}

impl std::error::Error for FfmpegError {}

impl From<std::io::Error> for FfmpegError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub type FfmpegResult<T> = Result<T, FfmpegError>;

pub fn extract_normalized_wav(
    ffmpeg_path: impl AsRef<Path>,
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
) -> FfmpegResult<String> {
    let ffmpeg_path = ffmpeg_path.as_ref();
    let input_path = input_path.as_ref();
    let output_path = output_path.as_ref();

    validate_ffmpeg_inputs(ffmpeg_path, input_path)?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let output = hidden_command(ffmpeg_path)
        .arg("-y")
        .arg("-i")
        .arg(input_path)
        .arg("-vn")
        .arg("-ac")
        .arg("1")
        .arg("-ar")
        .arg("16000")
        .arg("-af")
        .arg("loudnorm")
        .arg(output_path)
        .output()?;

    command_output_or_error(output)
}

pub fn extract_wav_segment(
    ffmpeg_path: impl AsRef<Path>,
    input_path: impl AsRef<Path>,
    start_seconds: f64,
    duration_seconds: f64,
    output_path: impl AsRef<Path>,
) -> FfmpegResult<String> {
    let ffmpeg_path = ffmpeg_path.as_ref();
    let input_path = input_path.as_ref();
    let output_path = output_path.as_ref();

    validate_ffmpeg_inputs(ffmpeg_path, input_path)?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let output = hidden_command(ffmpeg_path)
        .arg("-y")
        .arg("-ss")
        .arg(format_seconds(start_seconds))
        .arg("-i")
        .arg(input_path)
        .arg("-t")
        .arg(format_seconds(duration_seconds))
        .arg("-ac")
        .arg("1")
        .arg("-ar")
        .arg("16000")
        .arg(output_path)
        .output()?;

    command_output_or_error(output)
}

fn validate_ffmpeg_inputs(ffmpeg_path: &Path, input_path: &Path) -> FfmpegResult<()> {
    if !ffmpeg_path.is_file() {
        return Err(FfmpegError::MissingBinary(ffmpeg_path.to_path_buf()));
    }

    if !input_path.is_file() {
        return Err(FfmpegError::MissingInput(input_path.to_path_buf()));
    }

    Ok(())
}

fn command_output_or_error(output: std::process::Output) -> FfmpegResult<String> {
    let combined_output = combined_output(&output.stdout, &output.stderr);

    if output.status.success() {
        Ok(combined_output)
    } else {
        Err(FfmpegError::CommandFailed {
            status: output.status.to_string(),
            output: combined_output,
        })
    }
}

fn combined_output(stdout: &[u8], stderr: &[u8]) -> String {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);
    format!("{stdout}{stderr}").trim().to_string()
}

fn format_seconds(seconds: f64) -> String {
    format!("{seconds:.3}")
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
    fn missing_ffmpeg_binary_is_rejected_before_execution() {
        let error = extract_normalized_wav(
            PathBuf::from("/definitely/missing/ffmpeg"),
            PathBuf::from("/definitely/missing/input.mp4"),
            PathBuf::from("/tmp/output.wav"),
        )
        .expect_err("reject missing ffmpeg");

        assert!(matches!(error, FfmpegError::MissingBinary(_)));
    }

    #[test]
    #[cfg(unix)]
    fn fake_ffmpeg_binary_writes_output_wav() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("fake-ffmpeg");
        fs::create_dir_all(&dir).expect("create temp dir");
        let ffmpeg_path = dir.join("ffmpeg");
        let input_path = dir.join("input.mp4");
        let output_path = dir.join("audio.wav");
        let fixture_wav = dir.join("fixture.wav");

        fs::write(&input_path, b"video").expect("write input");
        fs::write(&fixture_wav, b"RIFF----WAVEfmt ").expect("write fixture");
        fs::write(
            &ffmpeg_path,
            format!(
                "#!/bin/sh\ncp '{}' \"${{11}}\"\necho ffmpeg-ok\n",
                fixture_wav.display()
            ),
        )
        .expect("write fake ffmpeg");
        fs::set_permissions(&ffmpeg_path, fs::Permissions::from_mode(0o755))
            .expect("mark fake ffmpeg executable");

        let output = extract_normalized_wav(&ffmpeg_path, &input_path, &output_path)
            .expect("run fake ffmpeg");

        assert!(output.contains("ffmpeg-ok"));
        assert_eq!(
            fs::read(&output_path).expect("read output"),
            fs::read(&fixture_wav).expect("read fixture")
        );

        fs::remove_dir_all(dir).expect("remove temp dir");
    }
}
