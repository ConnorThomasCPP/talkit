"""AI formatter for ticket update mode."""

import json
import re

from openai import OpenAI

SYSTEM_PROMPT = """You are a technical writing assistant for engineering ticket updates.

Return JSON only with this schema:
{
  "summary": "string",
  "wrong": ["string"],
  "done": ["string"],
  "next": ["string"]
}

Rules:
- Preserve technical meaning from the transcript.
- Do not invent details, outcomes, or timelines.
- Keep summary to one clear sentence (up to 25 words).
- Keep done/next/wrong items as complete phrases with useful context (target 8-18 words each).
- Avoid overly short fragments unless the transcript itself is very brief.
- If there is no explicit next step, return next as [].
- Never include markdown, prose wrappers, or extra keys."""


LEAKED_METADATA_PATTERNS = (
    re.compile(r"^\s*active application\s*:\s*.*$", re.IGNORECASE),
    re.compile(r"^\s*formatting style\s*:\s*.*$", re.IGNORECASE),
    re.compile(r"^\s*custom instructions\s*:\s*.*$", re.IGNORECASE),
    re.compile(r"^\s*raw transcript\s*:\s*.*$", re.IGNORECASE),
)

DONE_HEADING_RE = re.compile(
    r"^\s*what\s+i[\'’]?ve\s+do(?:ne|n)?(?:\s*:\s*(.*))?\s*$",
    re.IGNORECASE,
)
NEXT_HEADING_RE = re.compile(
    r"^\s*what\s+needs?(?:\s+to\s+happen\s+next)?(?:\s*:\s*(.*))?\s*$",
    re.IGNORECASE,
)


def _strip_bullet_prefix(line: str) -> str:
    return re.sub(r"^\s*[-*•]\s*", "", line).strip()


def _letters_only(text: str) -> str:
    return re.sub(r"[^a-z]", "", text.lower())


def _is_done_heading(line: str) -> bool:
    if DONE_HEADING_RE.match(line):
        return True
    compact = _letters_only(line)
    return compact.startswith(("whativedon", "whativdone", "whativeedon", "whativedon", "whativedo"))


def _is_next_heading(line: str) -> bool:
    if NEXT_HEADING_RE.match(line):
        return True
    compact = _letters_only(line)
    if compact.startswith("whatneeds"):
        return "next" in compact or "happennext" in compact or "toppennext" in compact
    return False


def _clean_item(line: str) -> str:
    item = _strip_bullet_prefix(line)
    # Drop obvious truncation artifacts such as a lone "C" bullet.
    if len(item) == 1 and item.isalpha():
        return ""
    if len(item) <= 2 and item.isalpha():
        return ""
    compact = _letters_only(item)
    if compact.startswith("what") and len(compact) < 18:
        return ""
    return item


def _sanitize_formatted_text(text: str, fallback: str) -> str:
    lines = [line for line in text.splitlines() if line.strip()]
    cleaned = [
        line for line in lines
        if not any(pattern.match(line) for pattern in LEAKED_METADATA_PATTERNS)
    ]

    if not cleaned:
        return fallback

    result = "\n".join(cleaned).strip()
    if not result:
        return fallback
    return _enforce_ticket_template(result, fallback)


def _render_ticket(
    summary: str,
    wrong_items: list[str],
    done_items: list[str],
    next_items: list[str],
) -> str:
    summary = (summary or "").strip() or "Update provided."
    alpha_count = len(re.findall(r"[A-Za-z]", summary))
    if alpha_count < 6 or summary.endswith(("'", '"', ":", "-")):
        if done_items:
            summary = done_items[0]
        elif next_items:
            summary = next_items[0]
        else:
            summary = "Update provided."
    if len(summary) > 140:
        summary = summary[:137].rstrip() + "..."

    done = [f"- {item}" for item in done_items[:4] if item]
    if not done:
        done = ["- No explicit action stated."]

    wrong = [f"- {item}" for item in wrong_items[:3] if item]
    if not wrong:
        wrong = [f"- {summary}"]

    nxt = [f"- {item}" for item in next_items[:3] if item]
    if not nxt:
        nxt = ["- No explicit next action stated."]

    return (
        "OVERALL SUMMARY:\n"
        f"{summary}\n\n"
        "WHAT WAS WRONG:\n"
        f"{chr(10).join(wrong)}\n\n"
        "WHAT I'VE DONE:\n"
        f"{chr(10).join(done)}\n\n"
        "WHAT NEEDS TO HAPPEN NEXT:\n"
        f"{chr(10).join(nxt)}"
    )


def _enforce_ticket_template(text: str, fallback: str) -> str:
    """Ensure output follows the required ticket-update structure."""
    normalized = text.strip().replace("\r\n", "\n")
    # Recover from merged bullet items like "- A.- B" produced by model glitches.
    normalized = re.sub(r"\.\s*-\s+", ".\n- ", normalized)
    normalized = re.sub(r"([a-z0-9])\s*-\s+([A-Z])", r"\1\n- \2", normalized)

    lines = [line.strip() for line in normalized.splitlines() if line.strip()]
    if not lines:
        lines = [fallback.strip()] if fallback.strip() else []
    if not lines:
        return "No update provided.\n\nWhat I've done:\n- No explicit action stated.\n\nWhat needs to happen next:\n- No explicit next action stated."

    summary = ""
    section = ""
    saw_heading = False
    done_items = []
    next_items = []

    for line in lines:
        done_match = DONE_HEADING_RE.match(line)
        if done_match or _is_done_heading(line):
            section = "done"
            saw_heading = True
            remainder = _clean_item(done_match.group(1) if done_match and done_match.group(1) else "")
            if remainder:
                done_items.append(remainder)
            continue

        next_match = NEXT_HEADING_RE.match(line)
        if next_match or _is_next_heading(line):
            section = "next"
            saw_heading = True
            remainder = _clean_item(next_match.group(1) if next_match and next_match.group(1) else "")
            if remainder:
                next_items.append(remainder)
            continue

        if not summary and not section and not line.startswith("-"):
            summary = line
            continue

        item = _clean_item(line)
        if not item:
            continue
        if section == "next":
            next_items.append(item)
        else:
            done_items.append(item)

    if not done_items and not next_items:
        done_items = [_clean_item(line) for line in lines if _clean_item(line)]

    if not summary:
        summary = done_items[0] if done_items else (next_items[0] if next_items else lines[0])
    if len(summary) > 140:
        summary = summary[:137].rstrip() + "..."

    if not done_items:
        done_items = [summary]

    if not next_items and not saw_heading:
        next_keywords = (
            "next", "follow", "verify", "check", "monitor", "pending", "need", "should", "assign",
        )
        next_candidates = [
            _clean_item(line) for line in lines
            if any(keyword in line.lower() for keyword in next_keywords)
        ]
        next_items = [item for item in next_candidates if item][:3]

    return _render_ticket(summary, [], done_items, next_items)


def format_transcript(
    transcript: str,
    context: dict,
    api_key: str,
) -> str:
    """Format transcript based on active app context.

    Args:
        transcript: Raw transcript with snippets already expanded
        context: Dict with 'app_name', 'style', 'instructions' keys
        api_key: OpenAI API key
    """
    if not api_key:
        return transcript

    app_name = context.get("app_name", "unknown")
    style = context.get("style", "generic")
    instructions = context.get("instructions", "")

    user_prompt = (
        "Create a ticket update from the transcript.\n"
        f"active_application: {app_name}\n"
        f"formatting_style: {style}\n"
    )
    if instructions:
        user_prompt += f"- custom_instructions: {instructions}\n"
    user_prompt += (
        "\nTranscript to format (between tags only):\n"
        "<BEGIN_TRANSCRIPT>\n"
        f"{transcript}\n"
        "</END_TRANSCRIPT>"
    )

    try:
        client = OpenAI(api_key=api_key)
        response = client.chat.completions.create(
            model="gpt-4o-mini",
            messages=[
                {"role": "system", "content": SYSTEM_PROMPT},
                {"role": "user", "content": user_prompt},
            ],
            response_format={"type": "json_object"},
            temperature=0.0,
            max_tokens=2048,
        )
        raw = (response.choices[0].message.content or "").strip()
        parsed = json.loads(raw)
        summary = str(parsed.get("summary", "")).strip()
        done_items = [
            _clean_item(str(item))
            for item in (parsed.get("done") or [])
            if _clean_item(str(item))
        ]
        wrong_items = [
            _clean_item(str(item))
            for item in (parsed.get("wrong") or [])
            if _clean_item(str(item))
        ]
        next_items = [
            _clean_item(str(item))
            for item in (parsed.get("next") or [])
            if _clean_item(str(item))
        ]
        return _render_ticket(summary, wrong_items, done_items, next_items)
    except Exception as e:
        print(f"Formatting error: {e}", file=__import__("sys").stderr)
        # Always fall back to deterministic local structure.
        return _enforce_ticket_template(transcript, transcript)
