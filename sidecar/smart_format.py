"""Local, rule-based smart formatting helpers."""

import re

GREETING_RE = re.compile(
    r"^\s*(hi|hello|hey)\s+([A-Za-z][A-Za-z'\-]*(?:\s+[A-Za-z][A-Za-z'\-]*)?)([,!]?)\s*(.*)$",
    re.IGNORECASE | re.DOTALL,
)

SIGNOFF_RE = re.compile(
    r"\b(thanks|thank you|kind regards|regards|best|cheers|sincerely)\b",
    re.IGNORECASE,
)

EMAIL_APPS = ("mail", "outlook", "gmail", "spark", "superhuman")


def apply_smart_formatting(transcript: str, context: dict) -> str:
    text = (transcript or "").replace("\r\n", "\n").strip()
    if not text:
        return transcript

    if not _is_email_context(context):
        return text

    if "\n" not in text:
        text = _split_single_line_email(text)

    return _enforce_email_spacing(text)


def _is_email_context(context: dict) -> bool:
    style = (context.get("style") or "").lower()
    app_name = (context.get("app_name") or "").lower()
    if style == "email":
        return True
    return any(app in app_name for app in EMAIL_APPS)


def _split_single_line_email(text: str) -> str:
    # Convert: "Hey Chris ... thanks" to greeting/body/signoff lines.
    m = GREETING_RE.match(text)
    if not m:
        return text

    greeting = m.group(1).capitalize()
    name = m.group(2).strip()
    comma = "," if m.group(3).strip() == "" else m.group(3).strip()
    rest = m.group(4).strip()
    greeting_line = f"{greeting} {name}{comma}"

    if not rest:
        return greeting_line

    split = _split_signoff(rest)
    if not split:
        return f"{greeting_line}\n\n{rest}"

    body, signoff = split
    return f"{greeting_line}\n\n{body}\n\n{signoff}"


def _split_signoff(text: str) -> tuple[str, str] | None:
    matches = list(SIGNOFF_RE.finditer(text))
    if not matches:
        return None

    idx = matches[-1].start()
    body = text[:idx].rstrip(" ,")
    signoff = text[idx:].strip()
    if not body or not signoff:
        return None
    return body, signoff


def _enforce_email_spacing(text: str) -> str:
    lines = [line.rstrip() for line in text.split("\n")]
    out: list[str] = []
    for line in lines:
        stripped = line.strip()
        if not stripped:
            if out and out[-1] != "":
                out.append("")
            continue

        if not out:
            out.append(stripped)
            continue

        prev = out[-1].strip() if out else ""
        # Add blank line before sign-off line.
        if SIGNOFF_RE.match(stripped) and prev != "":
            out.append("")
        # Add blank line after greeting line.
        if _looks_like_greeting(prev) and out[-1] != "":
            out.append("")

        out.append(stripped)

    while out and out[-1] == "":
        out.pop()
    return "\n".join(out)


def _looks_like_greeting(line: str) -> bool:
    return bool(re.match(r"^(hi|hello|hey)\s+[A-Za-z].*", line, re.IGNORECASE))
