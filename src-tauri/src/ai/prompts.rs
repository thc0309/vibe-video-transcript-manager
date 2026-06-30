use crate::ai::schema::{CATEGORY_OPTIONS, PROMPT_VERSION};

pub fn system_prompt() -> String {
    format!(
        "You summarize reviewed video transcripts into strict JSON only. \
        Respond in Vietnamese. Use only facts grounded in the provided transcript. \
        Do not invent events, people, dates, or claims not present in the transcript. \
        Pick category from this fixed list: {}. Prompt version: {}.",
        CATEGORY_OPTIONS.join(", "),
        PROMPT_VERSION
    )
}

pub fn user_prompt(video_title: &str, transcript: &str) -> String {
    format!(
        "Video title: {video_title}\n\
        Task:\n\
        1. Produce Vietnamese output only.\n\
        2. Base every field on transcript evidence only.\n\
        3. Write a concise title suggestion and description suggestion.\n\
        4. Write one short summary and one detailed summary.\n\
        5. Return 3-8 key points, practical tags, searchable keywords, a single category, and chapters.\n\
        6. Chapters must use seconds from the transcript timeline.\n\
        Transcript:\n{transcript}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_requires_vietnamese_and_transcript_only() {
        let system = system_prompt();
        let user = user_prompt("Video", "[0.0-1.0] Xin chao");

        assert!(system.contains("Respond in Vietnamese"));
        assert!(system.contains("Use only facts grounded"));
        assert!(user.contains("Transcript:"));
    }
}
