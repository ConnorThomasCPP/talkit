"""Dictionary corrections. Fixes common Whisper misheard words."""

import re


def apply_corrections(transcript: str, corrections: dict[str, str]) -> str:
    """Replace misheard words with correct versions.

    Args:
        transcript: The raw transcript text
        corrections: Dict mapping misheard words to correct words
                     e.g. {"kube nets": "Kubernetes"}

    Case-insensitive matching.
    """
    if not corrections:
        return transcript

    result = transcript
    for wrong, right in corrections.items():
        pattern = re.compile(re.escape(wrong), re.IGNORECASE)
        result = pattern.sub(right, result)

    return result
