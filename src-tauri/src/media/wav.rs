use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum WavError {
    Io(std::io::Error),
    Invalid(PathBuf),
    MissingData(PathBuf),
}

impl fmt::Display for WavError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "wav file operation failed: {error}"),
            Self::Invalid(path) => write!(formatter, "invalid wav file: {}", path.display()),
            Self::MissingData(path) => {
                write!(formatter, "wav data chunk missing: {}", path.display())
            }
        }
    }
}

impl std::error::Error for WavError {}

impl From<std::io::Error> for WavError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub type WavResult<T> = Result<T, WavError>;

pub fn duration_seconds(path: impl AsRef<Path>) -> WavResult<f64> {
    let path = path.as_ref();
    let bytes = fs::read(path)?;

    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::Invalid(path.to_path_buf()));
    }

    let mut offset = 12usize;
    let mut sample_rate = None;
    let mut byte_rate = None;
    let mut data_size = None;

    while offset + 8 <= bytes.len() {
        let chunk_id = &bytes[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let data_offset = offset + 8;

        if data_offset + chunk_size > bytes.len() {
            return Err(WavError::Invalid(path.to_path_buf()));
        }

        if chunk_id == b"fmt " {
            if chunk_size < 16 {
                return Err(WavError::Invalid(path.to_path_buf()));
            }

            sample_rate = Some(u32::from_le_bytes([
                bytes[data_offset + 4],
                bytes[data_offset + 5],
                bytes[data_offset + 6],
                bytes[data_offset + 7],
            ]));
            byte_rate = Some(u32::from_le_bytes([
                bytes[data_offset + 8],
                bytes[data_offset + 9],
                bytes[data_offset + 10],
                bytes[data_offset + 11],
            ]));
        } else if chunk_id == b"data" {
            data_size = Some(chunk_size as u32);
        }

        offset = data_offset + chunk_size + (chunk_size % 2);
    }

    let data_size = data_size.ok_or_else(|| WavError::MissingData(path.to_path_buf()))?;
    let byte_rate = byte_rate
        .filter(|rate| *rate > 0)
        .or_else(|| sample_rate.map(|rate| rate * 2))
        .ok_or_else(|| WavError::Invalid(path.to_path_buf()))?;

    Ok(data_size as f64 / byte_rate as f64)
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_wav_path() -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-duration-{unique_suffix}.wav"
        ))
    }

    #[test]
    fn duration_reads_pcm_wav_header() {
        let path = temp_wav_path();
        let sample_rate = 16_000u32;
        let bytes_per_sample = 2u32;
        let data_size = sample_rate * bytes_per_sample;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * bytes_per_sample).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_size.to_le_bytes());
        bytes.extend(std::iter::repeat_n(0u8, data_size as usize));

        fs::write(&path, bytes).expect("write wav");

        assert_eq!(duration_seconds(&path).expect("read duration"), 1.0);

        fs::remove_file(path).expect("remove wav");
    }
}
