"""Transcription module using OpenAI Speech-to-Text API."""

import io
from openai import OpenAI

PRIMARY_MODEL = "gpt-4o-transcribe"
FALLBACK_MODEL = "gpt-4o-mini-transcribe"
TRANSCRIPTION_PROMPT = (
    "Transcribe spoken English accurately with proper casing and punctuation. "
    "Do not invent words. Prefer standard email phrasing when clearly spoken "
    "(for example: 'Kind regards')."
)


def transcribe_audio(wav_bytes: bytes, api_key: str) -> str | None:
    """Send audio to OpenAI and return transcript text.

    Audio is sent over HTTPS and never written to disk.
    """
    if not api_key:
        return None

    try:
        client = OpenAI(api_key=api_key)

        audio_file = io.BytesIO(wav_bytes)
        audio_file.name = "recording.wav"

        try:
            response = client.audio.transcriptions.create(
                model=PRIMARY_MODEL,
                file=audio_file,
                response_format="text",
                prompt=TRANSCRIPTION_PROMPT,
            )
        except Exception:
            audio_file.seek(0)
            response = client.audio.transcriptions.create(
                model=FALLBACK_MODEL,
                file=audio_file,
                response_format="text",
                prompt=TRANSCRIPTION_PROMPT,
            )

        return response.strip() if response else None
    except Exception as e:
        print(f"Transcription error: {e}", file=__import__("sys").stderr)
        return None
