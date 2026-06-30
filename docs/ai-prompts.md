# AI Prompts

Prompt version: `2026-06-30.v1`

Rules enforced by the backend prompt builder:

- Output must be Vietnamese.
- Output must be grounded only in the approved transcript text.
- Category must come from the fixed MVP category list.
- Response must match the shared JSON schema used by OpenAI and Gemini.

Request payloads intentionally include transcript text only. No video or audio bytes are sent to cloud providers.
