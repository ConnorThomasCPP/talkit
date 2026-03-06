import { useState, useEffect } from "react";
import { invoke } from "../lib/ipc";

interface Snippet {
  trigger: string;
  expansion: string;
}

function Snippets() {
  const [snippets, setSnippets] = useState<Snippet[]>([]);
  const [newTrigger, setNewTrigger] = useState("");
  const [newExpansion, setNewExpansion] = useState("");

  useEffect(() => {
    loadSnippets();
  }, []);

  async function loadSnippets() {
    try {
      const data = await invoke<Snippet[]>("get_snippets");
      setSnippets(data);
    } catch {
      // Empty on first run
    }
  }

  async function saveSnippets(updated: Snippet[]) {
    setSnippets(updated);
    try {
      await invoke("save_snippets", { snippets: updated });
    } catch (e) {
      console.error("Failed to save snippets:", e);
    }
  }

  function addSnippet() {
    if (!newTrigger.trim() || !newExpansion.trim()) return;
    const updated = [...snippets, { trigger: newTrigger.trim().toLowerCase(), expansion: newExpansion.trim() }];
    saveSnippets(updated);
    setNewTrigger("");
    setNewExpansion("");
  }

  function removeSnippet(index: number) {
    const updated = snippets.filter((_, i) => i !== index);
    saveSnippets(updated);
  }

  function updateSnippet(index: number, field: keyof Snippet, value: string) {
    const updated = snippets.map((s, i) =>
      i === index ? { ...s, [field]: value } : s
    );
    saveSnippets(updated);
  }

  return (
    <div>
      <h2>Snippets</h2>
      <p style={{ color: "var(--text-secondary)", marginBottom: 16, fontSize: 14 }}>
        Say a trigger word and it will be expanded to the full text.
      </p>

      <table className="data-table">
        <thead>
          <tr>
            <th>Trigger Word</th>
            <th>Expands To</th>
            <th style={{ width: 80 }}>Actions</th>
          </tr>
        </thead>
        <tbody>
          {snippets.map((snippet, i) => (
            <tr key={i}>
              <td>
                <input
                  value={snippet.trigger}
                  onChange={(e) => updateSnippet(i, "trigger", e.target.value)}
                />
              </td>
              <td>
                <input
                  value={snippet.expansion}
                  onChange={(e) => updateSnippet(i, "expansion", e.target.value)}
                />
              </td>
              <td>
                <button
                  className="btn btn-danger"
                  onClick={() => removeSnippet(i)}
                >
                  Delete
                </button>
              </td>
            </tr>
          ))}
          <tr>
            <td>
              <input
                placeholder="e.g. linkedin"
                value={newTrigger}
                onChange={(e) => setNewTrigger(e.target.value)}
              />
            </td>
            <td>
              <input
                placeholder="e.g. https://linkedin.com/in/yourname"
                value={newExpansion}
                onChange={(e) => setNewExpansion(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && addSnippet()}
              />
            </td>
            <td>
              <button className="btn btn-primary" onClick={addSnippet}>
                Add
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}

export default Snippets;
