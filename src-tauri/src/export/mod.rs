use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde::Serialize;
use zip::write::SimpleFileOptions;

use crate::db::notes::{load_video_note, VideoNote};
use crate::db::summaries::{load_summary, SummaryRecord};
use crate::db::transcripts::list_transcript_segments;
use crate::db::videos::load_video_by_id;
use crate::subtitles::write_subtitle_files;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPaths {
    pub markdown_path: String,
    pub json_path: String,
    pub docx_path: String,
    pub srt_path: String,
    pub vtt_path: String,
}

pub fn export_all(
    database_path: impl AsRef<Path>,
    library_root: impl AsRef<Path>,
    video_id: &str,
) -> Result<ExportPaths, String> {
    let database_path = database_path.as_ref();
    let library_root = library_root.as_ref();
    let video = load_video_by_id(database_path, video_id).map_err(|error| error.to_string())?;
    let summary = load_summary(database_path, video_id).map_err(|error| error.to_string())?;
    let note = load_video_note(database_path, video_id).map_err(|error| error.to_string())?;
    let transcript = list_transcript_segments(database_path, video_id).map_err(|error| error.to_string())?;
    let export_dir = library_root.join("exports").join(video_id);
    fs::create_dir_all(&export_dir).map_err(|error| error.to_string())?;

    let markdown_path = export_dir.join("export.md");
    let json_path = export_dir.join("export.json");
    let docx_path = export_dir.join("export.docx");
    let subtitles = write_subtitle_files(
        &library_root.join("videos").join(video_id).join("artifacts"),
        &transcript,
    )
    .map_err(|error| error.to_string())?;
    let generated_srt = export_dir.join("subtitle.srt");
    let generated_vtt = export_dir.join("subtitle.vtt");

    fs::copy(&subtitles.srt_path, &generated_srt).map_err(|error| error.to_string())?;
    fs::copy(&subtitles.vtt_path, &generated_vtt).map_err(|error| error.to_string())?;

    let markdown = build_markdown(&video.title, &video.description, summary.as_ref(), &note, &transcript);
    fs::write(&markdown_path, markdown).map_err(|error| error.to_string())?;

    let json_value = serde_json::json!({
        "video": video,
        "summary": summary,
        "note": note,
        "transcript": transcript,
    });
    fs::write(
        &json_path,
        serde_json::to_vec_pretty(&json_value).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;

    write_docx(
        &docx_path,
        &video.title,
        &build_docx_body(summary.as_ref(), &note, &transcript),
    )?;

    Ok(ExportPaths {
        markdown_path: markdown_path.display().to_string(),
        json_path: json_path.display().to_string(),
        docx_path: docx_path.display().to_string(),
        srt_path: generated_srt.display().to_string(),
        vtt_path: generated_vtt.display().to_string(),
    })
}

pub fn export_bundle(
    database_path: impl AsRef<Path>,
    library_root: impl AsRef<Path>,
    video_id: &str,
    destination_path: impl AsRef<Path>,
) -> Result<(), String> {
    let paths = export_all(database_path, library_root, video_id)?;
    let destination_path = destination_path.as_ref();

    if let Some(parent) = destination_path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let file = File::create(destination_path).map_err(|error| error.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    add_file_to_zip(&mut zip, Path::new(&paths.markdown_path), "export.md", options)?;
    add_file_to_zip(&mut zip, Path::new(&paths.json_path), "export.json", options)?;
    add_file_to_zip(&mut zip, Path::new(&paths.docx_path), "export.docx", options)?;
    add_file_to_zip(&mut zip, Path::new(&paths.srt_path), "subtitle.srt", options)?;
    add_file_to_zip(&mut zip, Path::new(&paths.vtt_path), "subtitle.vtt", options)?;

    zip.finish().map_err(|error| error.to_string())?;
    Ok(())
}

fn build_markdown(
    title: &str,
    description: &Option<String>,
    summary: Option<&SummaryRecord>,
    note: &VideoNote,
    transcript: &[crate::db::transcripts::TranscriptSegment],
) -> String {
    let mut output = format!("# {title}\n\n");
    if let Some(description) = description {
        output.push_str(&format!("{description}\n\n"));
    }
    if let Some(summary) = summary {
        output.push_str("## Summary\n\n");
        output.push_str(summary.short_summary.as_deref().unwrap_or(""));
        output.push_str("\n\n## Key Points\n\n");
        for point in &summary.key_points {
            output.push_str(&format!("- {point}\n"));
        }
        output.push_str("\n## Chapters\n\n");
        for chapter in &summary.chapters {
            output.push_str(&format!(
                "- {:.0}s - {:.0}s: {}\n",
                chapter.start_time_seconds, chapter.end_time_seconds, chapter.title
            ));
        }
        output.push('\n');
    }
    output.push_str("## Notes\n\n");
    output.push_str(&note.markdown);
    output.push_str("\n\n## Transcript\n\n");
    for segment in transcript {
        let text = segment
            .reviewed_text
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(&segment.raw_text);
        output.push_str(&format!(
            "- [{:.0}s - {:.0}s] {}\n",
            segment.start_time_seconds, segment.end_time_seconds, text
        ));
    }
    output
}

fn build_docx_body(
    summary: Option<&SummaryRecord>,
    note: &VideoNote,
    transcript: &[crate::db::transcripts::TranscriptSegment],
) -> String {
    let mut body = String::new();
    if let Some(summary) = summary {
        body.push_str(&paragraph("Summary", true));
        body.push_str(&paragraph(summary.short_summary.as_deref().unwrap_or(""), false));
        body.push_str(&paragraph("Key Points", true));
        for point in &summary.key_points {
            body.push_str(&paragraph(&format!("• {point}"), false));
        }
    }
    if !note.markdown.trim().is_empty() {
        body.push_str(&paragraph("Notes", true));
        body.push_str(&paragraph(&note.markdown, false));
    }
    body.push_str(&paragraph("Transcript", true));
    for segment in transcript {
        let text = segment
            .reviewed_text
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(&segment.raw_text);
        body.push_str(&paragraph(
            &format!(
                "[{:.0}s - {:.0}s] {}",
                segment.start_time_seconds, segment.end_time_seconds, text
            ),
            false,
        ));
    }
    body
}

fn paragraph(text: &str, bold: bool) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    if bold {
        format!(
            "<w:p><w:r><w:rPr><w:b/></w:rPr><w:t>{escaped}</w:t></w:r></w:p>"
        )
    } else {
        format!("<w:p><w:r><w:t>{escaped}</w:t></w:r></w:p>")
    }
}

fn write_docx(path: &Path, title: &str, body: &str) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|error| error.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"#)
        .map_err(|error| error.to_string())?;

    zip.add_directory("_rels", options)
        .map_err(|error| error.to_string())?;
    zip.start_file("_rels/.rels", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#)
        .map_err(|error| error.to_string())?;

    zip.add_directory("docProps", options)
        .map_err(|error| error.to_string())?;
    zip.start_file("docProps/core.xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
 xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>{}</dc:title>
</cp:coreProperties>"#,
            title
        )
        .as_bytes(),
    )
    .map_err(|error| error.to_string())?;
    zip.start_file("docProps/app.xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
  <Application>Codex</Application>
</Properties>"#)
        .map_err(|error| error.to_string())?;

    zip.add_directory("word", options)
        .map_err(|error| error.to_string())?;
    zip.start_file("word/document.xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {}
  </w:body>
</w:document>"#,
            body
        )
        .as_bytes(),
    )
    .map_err(|error| error.to_string())?;

    zip.finish().map_err(|error| error.to_string())?;
    Ok(())
}

fn add_file_to_zip(
    zip: &mut zip::ZipWriter<File>,
    source_path: &Path,
    entry_name: &str,
    options: SimpleFileOptions,
) -> Result<(), String> {
    let mut source = File::open(source_path).map_err(|error| error.to_string())?;
    zip.start_file(entry_name, options)
        .map_err(|error| error.to_string())?;
    io::copy(&mut source, zip).map_err(|error| error.to_string())?;
    Ok(())
}
