import { useEffect, useState } from "react";
import { invoke } from "../lib/ipc";

type ContextMode = "generic" | "email" | "ticket_update";

function Contexts() {
  const [mode, setMode] = useState<ContextMode>("generic");

  useEffect(() => {
    loadSettings();
  }, []);

  async function loadSettings() {
    try {
      const settings = await invoke<{
        forced_context_mode: string;
      }>("get_settings");
      if (["generic", "email", "ticket_update"].includes(settings.forced_context_mode)) {
        setMode(settings.forced_context_mode as ContextMode);
      } else {
        setMode("generic");
      }
    } catch {
      setMode("generic");
    }
  }

  async function saveMode(nextMode: ContextMode) {
    setMode(nextMode);
    try {
      const settings = await invoke<{
        hotkey: string;
        mode: string;
        mic_device: string;
        smart_formatting: boolean;
        forced_context_mode: string;
        api_key: string;
      }>("get_settings");
      await invoke("save_settings", {
        settings: {
          hotkey: settings.hotkey,
          mode: settings.mode,
          mic_device: settings.mic_device,
          smart_formatting: Boolean(settings.smart_formatting),
          forced_context_mode: nextMode,
          api_key: settings.api_key ?? "",
        },
      });
    } catch (e) {
      console.error("Failed to save context mode:", e);
    }
  }

  return (
    <div>
      <h2>Context Mode</h2>
      <p style={{ color: "var(--text-secondary)", marginBottom: 16, fontSize: 14 }}>
        Choose one global mode for dictation output.
      </p>
      <div className="card">
        <div className="form-group">
          <label>Mode</label>
          <select
            value={mode}
            onChange={(e) => saveMode(e.target.value as ContextMode)}
          >
            <option value="generic">Generic</option>
            <option value="email">Email</option>
            <option value="ticket_update">Ticket Update</option>
          </select>
        </div>
      </div>
    </div>
  );
}

export default Contexts;
