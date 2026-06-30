use reqwest::blocking::Client;
use serde_json::Value;

use crate::ai::schema::{
    output_schema_json, validate_output, AiSummaryOutput, DEFAULT_GEMINI_MODEL,
};

pub fn summarize(
    api_key: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<(AiSummaryOutput, String), String> {
    if api_key.trim().is_empty() {
        return Err("Gemini API key is missing".to_string());
    }

    let request_body = serde_json::json!({
        "systemInstruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": [{
            "role": "user",
            "parts": [{ "text": user_prompt }]
        }],
        "generationConfig": {
            "responseMimeType": "application/json",
            "responseJsonSchema": output_schema_json()
        }
    });

    let endpoint = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        DEFAULT_GEMINI_MODEL, api_key
    );
    let client = Client::new();
    let response = client
        .post(endpoint)
        .json(&request_body)
        .send()
        .map_err(|error| format!("Gemini request failed: {error}"))?;

    let status = response.status();
    let body: Value = response
        .json()
        .map_err(|error| format!("Gemini response was not valid JSON: {error}"))?;

    if !status.is_success() {
        let message = body["error"]["message"]
            .as_str()
            .unwrap_or("Gemini request failed");
        return Err(format!("Gemini API error: {message}"));
    }

    let output_text = body["candidates"]
        .as_array()
        .and_then(|candidates| candidates.first())
        .and_then(|candidate| candidate["content"]["parts"].as_array())
        .and_then(|parts| parts.first())
        .and_then(|part| part["text"].as_str())
        .ok_or_else(|| "Gemini response did not include structured output text".to_string())?;

    let parsed: AiSummaryOutput = serde_json::from_str(output_text)
        .map_err(|error| format!("Gemini structured output parsing failed: {error}"))?;

    Ok((validate_output(parsed)?, DEFAULT_GEMINI_MODEL.to_string()))
}
