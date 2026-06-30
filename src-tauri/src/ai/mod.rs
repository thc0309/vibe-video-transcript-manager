pub mod gemini;
pub mod openai;
pub mod prompts;
pub mod schema;

use crate::settings::app::DefaultProvider;

use self::prompts::{system_prompt, user_prompt};
use self::schema::{AiSummaryOutput, PROMPT_VERSION};

pub fn summarize_transcript(
    provider: DefaultProvider,
    api_key: &str,
    video_title: &str,
    transcript: &str,
) -> Result<(AiSummaryOutput, String, String), String> {
    let system = system_prompt();
    let user = user_prompt(video_title, transcript);

    let (output, model) = match provider {
        DefaultProvider::Openai => openai::summarize(api_key, &system, &user)?,
        DefaultProvider::Gemini => gemini::summarize(api_key, &system, &user)?,
        DefaultProvider::Unset => return Err("Choose an AI provider before summarizing".to_string()),
    };

    Ok((output, model, PROMPT_VERSION.to_string()))
}
