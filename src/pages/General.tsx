import { useState, useEffect } from "react";
import { invoke } from "../lib/ipc";

function General() {
  const [apiKey, setApiKey] = useState("");
  const [apiKeySet, setApiKeySet] = useState(false);
  const [hotkey, setHotkey] = useState("Ctrl");
  const [recordingHotkey, setRecordingHotkey] = useState(false);
  const [micDevice, setMicDevice] = useState("default");
  const [mode, setMode] = useState<"push_to_talk" | "toggle">("push_to_talk");
  const [smartFormatting, setSmartFormatting] = useState(false);
  const [forcedContextMode, setForcedContextMode] = useState<"generic" | "email" | "ticket_update">("generic");

  useEffect(() => {
    loadSettings();
  }, []);

  async function loadSettings() {
    try {
      const settings = await invoke<{
        hotkey: string;
        mode: string;
        mic_device: string;
        smart_formatting: boolean;
        forced_context_mode: string;
        api_key: string;
        api_key_set: boolean;
      }>("get_settings");
      setHotkey(settings.hotkey);
      setMode(settings.mode as "push_to_talk" | "toggle");
      setMicDevice(settings.mic_device);
      setSmartFormatting(Boolean(settings.smart_formatting));
      setForcedContextMode(
        (["generic", "email", "ticket_update"].includes(settings.forced_context_mode)
          ? settings.forced_context_mode
          : "generic") as "generic" | "email" | "ticket_update"
      );
      setApiKey(settings.api_key ?? "");
      setApiKeySet(settings.api_key_set);
    } catch {
      // Use defaults on first run
    }
  }

  async function saveApiKey() {
    if (!apiKey.trim()) return;
    try {
      await invoke("set_api_key", { key: apiKey });
      setApiKeySet(true);
    } catch (e) {
      console.error("Failed to save API key:", e);
    }
  }

  async function saveSettings() {
    try {
      await invoke("save_settings", {
        settings: {
          hotkey,
          mode,
          mic_device: micDevice,
          smart_formatting: smartFormatting,
          forced_context_mode: forcedContextMode,
          api_key: apiKey,
        },
      });
    } catch (e) {
      console.error("Failed to save settings:", e);
    }
  }

  function handleHotkeyRecord(e: React.KeyboardEvent) {
    if (!recordingHotkey) return;
    e.preventDefault();
    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    if (e.metaKey) parts.push("Meta");
    if (!["Control", "Shift", "Alt", "Meta"].includes(e.key)) {
      parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    }
    if (parts.length > 0) {
      setHotkey(parts.join("+"));
      setRecordingHotkey(false);
    }
  }

  return (
    <div>
      <h2>General Settings</h2>

      <div className="card">
        <h3>OpenAI API Key</h3>
        <div className="form-group">
          <label>
            {apiKeySet
              ? "API key is saved in your local app settings file."
              : "Enter your OpenAI API key (stored locally in app settings)."}
          </label>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <input
              type="password"
              placeholder={apiKeySet ? "••••••••••••••••" : "sk-..."}
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
            />
            <button className="btn btn-primary" onClick={saveApiKey}>
              {apiKeySet ? "Update" : "Save"}
            </button>
          </div>
        </div>
      </div>

      <div className="card">
        <h3>Hotkey</h3>
        <div className="form-group">
          <label>Press to start/stop recording</label>
          <div
            style={{ display: "flex", alignItems: "center" }}
            onKeyDown={handleHotkeyRecord}
            tabIndex={0}
          >
            <span className="hotkey-display">{hotkey}</span>
            <button
              className={`hotkey-record-btn ${recordingHotkey ? "recording" : ""}`}
              onClick={() => setRecordingHotkey(!recordingHotkey)}
            >
              {recordingHotkey ? "Press any key..." : "Change"}
            </button>
          </div>
        </div>
      </div>

      <div className="card">
        <h3>Recording Mode</h3>
        <div className="form-group">
          <label>How the hotkey triggers recording</label>
          <select
            value={mode}
            onChange={(e) =>
              setMode(e.target.value as "push_to_talk" | "toggle")
            }
          >
            <option value="push_to_talk">Push to Talk (hold key)</option>
            <option value="toggle">Toggle (press to start/stop)</option>
          </select>
        </div>
      </div>

      <div className="card">
        <h3>Microphone</h3>
        <div className="form-group">
          <label>Select input device</label>
          <select
            value={micDevice}
            onChange={(e) => setMicDevice(e.target.value)}
          >
            <option value="default">System Default</option>
          </select>
        </div>
      </div>

      <div className="card">
        <h3>Context Mode</h3>
        <div className="form-group">
          <label>Use one mode globally for all transcription formatting</label>
          <select
            value={forcedContextMode}
            onChange={(e) =>
              setForcedContextMode(
                e.target.value as "generic" | "email" | "ticket_update"
              )
            }
          >
            <option value="generic">Generic</option>
            <option value="email">Email</option>
            <option value="ticket_update">Ticket Update</option>
          </select>
        </div>
      </div>

      <div className="card">
        <h3>Smart Formatting</h3>
        <div className="form-group">
          <label>
            Apply lightweight local formatting for email-like dictation
            (line break after greeting and before sign-off).
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <input
              type="checkbox"
              checked={smartFormatting}
              onChange={(e) => setSmartFormatting(e.target.checked)}
              style={{ width: "auto" }}
            />
            Enable Smart formatting
          </label>
        </div>
      </div>

      <button className="btn btn-primary" onClick={saveSettings}>
        Save Settings
      </button>
    </div>
  );
}

export default General;
