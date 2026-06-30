use serde::{Deserialize, Serialize};

use crate::db::summaries::ChapterRecord;

pub const PROMPT_VERSION: &str = "2026-06-30.v1";
pub const DEFAULT_OPENAI_MODEL: &str = "gpt-5-mini";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
pub const OUTPUT_SCHEMA_NAME: &str = "video_summary";

pub const CATEGORY_OPTIONS: &[&str] = &[
    "Education",
    "Finance",
    "Technology",
    "Business",
    "Marketing",
    "Health",
    "Legal",
    "Personal Project",
    "News",
    "Other",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSummaryOutput {
    pub title_suggestion: String,
    pub description_suggestion: String,
    pub short_summary: String,
    pub detailed_summary: String,
    pub key_points: Vec<String>,
    pub tags: Vec<String>,
    pub keywords: Vec<String>,
    pub category: String,
    pub chapters: Vec<ChapterRecord>,
}

pub fn output_schema_json() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": [
            "titleSuggestion",
            "descriptionSuggestion",
            "shortSummary",
            "detailedSummary",
            "keyPoints",
            "tags",
            "keywords",
            "category",
            "chapters"
        ],
        "properties": {
            "titleSuggestion": { "type": "string" },
            "descriptionSuggestion": { "type": "string" },
            "shortSummary": { "type": "string" },
            "detailedSummary": { "type": "string" },
            "keyPoints": {
                "type": "array",
                "items": { "type": "string" },
                "minItems": 3
            },
            "tags": {
                "type": "array",
                "items": { "type": "string" }
            },
            "keywords": {
                "type": "array",
                "items": { "type": "string" }
            },
            "category": {
                "type": "string",
                "enum": CATEGORY_OPTIONS
            },
            "chapters": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["title", "startTimeSeconds", "endTimeSeconds"],
                    "properties": {
                        "title": { "type": "string" },
                        "startTimeSeconds": { "type": "number" },
                        "endTimeSeconds": { "type": "number" }
                    }
                }
            }
        }
    })
}

pub fn validate_output(mut output: AiSummaryOutput) -> Result<AiSummaryOutput, String> {
    output.title_suggestion = output.title_suggestion.trim().to_string();
    output.description_suggestion = output.description_suggestion.trim().to_string();
    output.short_summary = output.short_summary.trim().to_string();
    output.detailed_summary = output.detailed_summary.trim().to_string();
    output.key_points = output
        .key_points
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    output.tags = output
        .tags
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    output.keywords = output
        .keywords
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    output.category = output.category.trim().to_string();

    if output.title_suggestion.is_empty()
        || output.short_summary.is_empty()
        || output.detailed_summary.is_empty()
    {
        return Err("summary output is missing required text fields".to_string());
    }

    if output.key_points.len() < 3 {
        return Err("summary output must contain at least three key points".to_string());
    }

    if !CATEGORY_OPTIONS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(&output.category))
    {
        output.category = "Other".to_string();
    } else if let Some(matched) = CATEGORY_OPTIONS
        .iter()
        .find(|candidate| candidate.eq_ignore_ascii_case(&output.category))
    {
        output.category = (*matched).to_string();
    }

    for chapter in &output.chapters {
        if chapter.title.trim().is_empty() {
            return Err("chapter title cannot be empty".to_string());
        }
        if chapter.end_time_seconds < chapter.start_time_seconds {
            return Err("chapter end time cannot be before start time".to_string());
        }
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_schema_lists_category_enum() {
        let schema = output_schema_json();
        let category_enum = schema["properties"]["category"]["enum"]
            .as_array()
            .expect("category enum");

        assert!(category_enum.iter().any(|value| value == "Technology"));
    }

    #[test]
    fn validate_output_normalizes_unknown_category() {
        let output = validate_output(AiSummaryOutput {
            title_suggestion: " Tieu de ".to_string(),
            description_suggestion: " Mo ta ".to_string(),
            short_summary: " ngan ".to_string(),
            detailed_summary: " dai ".to_string(),
            key_points: vec!["a".to_string(), "b".to_string(), "c".to_string()],
            tags: vec![" tag ".to_string()],
            keywords: vec![" kw ".to_string()],
            category: "Unknown".to_string(),
            chapters: vec![ChapterRecord {
                title: "Mo dau".to_string(),
                start_time_seconds: 0.0,
                end_time_seconds: 10.0,
            }],
        })
        .expect("validate");

        assert_eq!(output.category, "Other");
        assert_eq!(output.tags, vec!["tag".to_string()]);
    }
}
