"""Snippet expansion engine. Replaces trigger words with full text."""

import re


def expand_snippets(transcript: str, snippets: dict[str, str]) -> str:
    """Replace trigger words in transcript with their expansions.

    Args:
        transcript: The raw transcript text
        snippets: Dict mapping trigger words to their expansions
                  e.g. {"linkedin": "https://linkedin.com/in/user"}

    Case-insensitive matching, preserves surrounding text.
    """
    if not snippets:
        return transcript

    result = transcript
    for trigger, expansion in snippets.items():
        # Match whole words only, case-insensitive
        pattern = re.compile(r"\b" + re.escape(trigger) + r"\b", re.IGNORECASE)
        result = pattern.sub(expansion, result)

    return result
