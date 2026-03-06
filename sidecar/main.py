"""
Talkit Python Sidecar
Communicates with the Tauri Rust backend via stdin/stdout JSON messages.
Handles: audio capture, transcription, formatting, snippet expansion.
"""

import json
import sys
from audio import AudioRecorder
from transcribe import transcribe_audio
from snippets import expand_snippets
from dictionary import apply_corrections
from smart_format import apply_smart_formatting
from formatter import format_transcript


recorder = AudioRecorder()


def send_message(msg: dict):
    """Send a JSON message to the Rust backend via stdout."""
    sys.stdout.write(json.dumps(msg) + "\n")
    sys.stdout.flush()


def handle_command(cmd: dict):
    """Process a command from the Rust backend."""
    action = cmd.get("action")

    if action == "start_recording":
        mic_device = cmd.get("mic_device", "default")
        recorder.start(mic_device)
        send_message({"status": "recording_started"})

    elif action == "stop_recording":
        audio_data = recorder.stop()
        if audio_data is None:
            send_message({"status": "error", "message": "No audio recorded"})
            return

        api_key = cmd.get("api_key", "")
        snippets = cmd.get("snippets", {})
        corrections = cmd.get("corrections", {})
        context = cmd.get("context", {})
        smart_formatting = bool(cmd.get("smart_formatting", False))
        style = str(context.get("style", "generic")).lower()

        # Step 1: Transcribe
        transcript = transcribe_audio(audio_data, api_key)
        if transcript is None:
            send_message({"status": "error", "message": "Transcription failed"})
            return

        # Step 2: Apply dictionary corrections
        transcript = apply_corrections(transcript, corrections)

        # Step 3: Expand snippets
        transcript = expand_snippets(transcript, snippets)

        # Step 4: Optional local smart formatting
        if smart_formatting:
            transcript = apply_smart_formatting(transcript, context)

        # Step 5: AI polish only for ticket updates
        if style == "ticket_update":
            transcript = format_transcript(transcript, context, api_key)

        # Step 6: Return text
        formatted = transcript

        send_message({"status": "transcription_complete", "text": formatted})

    elif action == "ping":
        send_message({"status": "pong"})

    else:
        send_message({"status": "error", "message": f"Unknown action: {action}"})


def main():
    """Main loop: read JSON commands from stdin."""
    send_message({"status": "ready"})

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            cmd = json.loads(line)
            handle_command(cmd)
        except json.JSONDecodeError:
            send_message({"status": "error", "message": "Invalid JSON"})
        except Exception as e:
            send_message({"status": "error", "message": str(e)})


if __name__ == "__main__":
    main()
