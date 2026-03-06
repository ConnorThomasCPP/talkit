import { useState, useEffect } from "react";
import { invoke } from "../lib/ipc";

interface Correction {
  from: string;
  to: string;
}

function Dictionary() {
  const [corrections, setCorrections] = useState<Correction[]>([]);
  const [newFrom, setNewFrom] = useState("");
  const [newTo, setNewTo] = useState("");

  useEffect(() => {
    loadDictionary();
  }, []);

  async function loadDictionary() {
    try {
      const data = await invoke<Correction[]>("get_dictionary");
      setCorrections(data);
    } catch {
      // Empty on first run
    }
  }

  async function saveDictionary(updated: Correction[]) {
    setCorrections(updated);
    try {
      await invoke("save_dictionary", { corrections: updated });
    } catch (e) {
      console.error("Failed to save dictionary:", e);
    }
  }

  function addCorrection() {
    if (!newFrom.trim() || !newTo.trim()) return;
    const updated = [...corrections, { from: newFrom.trim().toLowerCase(), to: newTo.trim() }];
    saveDictionary(updated);
    setNewFrom("");
    setNewTo("");
  }

  function removeCorrection(index: number) {
    const updated = corrections.filter((_, i) => i !== index);
    saveDictionary(updated);
  }

  function updateCorrection(index: number, field: keyof Correction, value: string) {
    const updated = corrections.map((c, i) =>
      i === index ? { ...c, [field]: value } : c
    );
    saveDictionary(updated);
  }

  return (
    <div>
      <h2>Dictionary</h2>
      <p style={{ color: "var(--text-secondary)", marginBottom: 16, fontSize: 14 }}>
        Correct words that Whisper frequently gets wrong — names, jargon, technical terms.
      </p>

      <table className="data-table">
        <thead>
          <tr>
            <th>Whisper Hears</th>
            <th>Replace With</th>
            <th style={{ width: 80 }}>Actions</th>
          </tr>
        </thead>
        <tbody>
          {corrections.map((c, i) => (
            <tr key={i}>
              <td>
                <input
                  value={c.from}
                  onChange={(e) => updateCorrection(i, "from", e.target.value)}
                />
              </td>
              <td>
                <input
                  value={c.to}
                  onChange={(e) => updateCorrection(i, "to", e.target.value)}
                />
              </td>
              <td>
                <button
                  className="btn btn-danger"
                  onClick={() => removeCorrection(i)}
                >
                  Delete
                </button>
              </td>
            </tr>
          ))}
          <tr>
            <td>
              <input
                placeholder="e.g. kube nets"
                value={newFrom}
                onChange={(e) => setNewFrom(e.target.value)}
              />
            </td>
            <td>
              <input
                placeholder="e.g. Kubernetes"
                value={newTo}
                onChange={(e) => setNewTo(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && addCorrection()}
              />
            </td>
            <td>
              <button className="btn btn-primary" onClick={addCorrection}>
                Add
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}

export default Dictionary;
