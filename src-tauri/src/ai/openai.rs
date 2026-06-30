use reqwest::blocking::Client;
use serde_json::Value;

use crate::ai::schema::{output_schema_json, validate_output, AiSummaryOutput, DEFAULT_OPENAI_MODEL, OUTPUT_SCHEMA_NAME};

pub fn summarize(
    api_key: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<(AiSummaryOutput, String), String> {
    if api_key.trim().is_empty() {
        return Err("OpenAI API key is missing".to_string());
    }

    let request_body = serde_json::json!({
        "model": DEFAULT_OPENAI_MODEL,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": system_prompt }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": user_prompt }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": OUTPUT_SCHEMA_NAME,
                "strict": true,
                "schema": output_schema_json()
            }
        }
    });

    let client = Client::new();
    let response = client
        .post("https://api.openai.com/v1/responses")
        .bearer_auth(api_key)
        .json(&request_body)
        .send()
        .map_err(|error| format!("OpenAI request failed: {error}"))?;

    let status = response.status();
    let body: Value = response
        .json()
        .map_err(|error| format!("OpenAI response was not valid JSON: {error}"))?;

    if !status.is_success() {
        let message = body["error"]["message"]
            .as_str()
            .unwrap_or("OpenAI request failed");
        return Err(format!("OpenAI API error: {message}"));
    }

    let output_text = extract_output_text(&body)
        .ok_or_else(|| "OpenAI response did not include structured output text".to_string())?;
    let parsed: AiSummaryOutput = serde_json::from_str(&output_text)
        .map_err(|error| format!("OpenAI structured output parsing failed: {error}"))?;

    Ok((
        validate_output(parsed)?,
        body["model"].as_str().unwrap_or(DEFAULT_OPENAI_MODEL).to_string(),
    ))
}

fn extract_output_text(body: &Value) -> Option<String> {
    if let Some(text) = body["output_text"].as_str() {
        return Some(text.to_string());
    }

    body["output"]
        .as_array()
        .and_then(|items| {
            items.iter().find_map(|item| {
                item["content"].as_array().and_then(|content| {
                    content.iter().find_map(|entry| {
                        entry["text"]
                            .as_str()
                            .map(ToString::to_string)
                            .or_else(|| entry["json"].as_str().map(ToString::to_string))
                    })
                })
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_output_text_from_documented_shape() {
        let body = serde_json::json!({
            "output": [{
                "content": [{
                    "text": "{\"titleSuggestion\":\"A\",\"descriptionSuggestion\":\"B\",\"shortSummary\":\"C\",\"detailedSummary\":\"D\",\"keyPoints\":[\"1\",\"2\",\"3\"],\"tags\":[],\"keywords\":[],\"category\":\"Technology\",\"chapters\":[]}"
                }]
            }]
        });

        assert!(extract_output_text(&body).is_some());
    }
}
