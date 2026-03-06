"""Audio capture module. Records from microphone to in-memory buffer."""

import io
import threading
import numpy as np
import sounddevice as sd


SAMPLE_RATE = 16000  # Whisper expects 16kHz
CHANNELS = 1
TAIL_TRIM_MS = 120  # Remove release-key/noise tail for push-to-talk


class AudioRecorder:
    def __init__(self):
        self._buffer: list[np.ndarray] = []
        self._stream: sd.InputStream | None = None
        self._lock = threading.Lock()
        self._recording = False

    def _callback(self, indata: np.ndarray, frames: int, time_info, status):
        if status:
            pass  # Ignore overflow warnings
        with self._lock:
            self._buffer.append(indata.copy())

    def start(self, device: str = "default"):
        """Start recording from the microphone."""
        with self._lock:
            self._buffer = []
            self._recording = True

        device_id = None if device == "default" else int(device)
        self._stream = sd.InputStream(
            samplerate=SAMPLE_RATE,
            channels=CHANNELS,
            dtype="float32",
            device=device_id,
            callback=self._callback,
        )
        self._stream.start()

    def stop(self) -> bytes | None:
        """Stop recording and return WAV bytes. Audio never touches disk."""
        if self._stream is None:
            return None

        self._stream.stop()
        self._stream.close()
        self._stream = None

        with self._lock:
            self._recording = False
            if not self._buffer:
                return None
            audio = np.concatenate(self._buffer, axis=0)
            self._buffer = []

        trim_samples = int((SAMPLE_RATE * TAIL_TRIM_MS) / 1000)
        if audio.shape[0] > trim_samples:
            audio = audio[:-trim_samples]

        # Convert to WAV in memory
        wav_buffer = io.BytesIO()
        import wave

        with wave.open(wav_buffer, "wb") as wf:
            wf.setnchannels(CHANNELS)
            wf.setsampwidth(2)  # 16-bit
            wf.setframerate(SAMPLE_RATE)
            # Convert float32 [-1, 1] to int16
            audio_int16 = (audio * 32767).astype(np.int16)
            wf.writeframes(audio_int16.tobytes())

        wav_bytes = wav_buffer.getvalue()
        wav_buffer.close()
        return wav_bytes
