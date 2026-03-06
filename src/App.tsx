import { useState } from "react";
import General from "./pages/General";
import Snippets from "./pages/Snippets";
import Dictionary from "./pages/Dictionary";
import Contexts from "./pages/Contexts";

type Tab = "general" | "snippets" | "dictionary" | "contexts";

function App() {
  const [activeTab, setActiveTab] = useState<Tab>("general");
  const [isRecording] = useState(false);

  const tabs: { id: Tab; label: string }[] = [
    { id: "general", label: "General" },
    { id: "snippets", label: "Snippets" },
    { id: "dictionary", label: "Dictionary" },
    { id: "contexts", label: "Contexts" },
  ];

  const renderPage = () => {
    switch (activeTab) {
      case "general":
        return <General />;
      case "snippets":
        return <Snippets />;
      case "dictionary":
        return <Dictionary />;
      case "contexts":
        return <Contexts />;
    }
  };

  return (
    <>
      <div className="sidebar">
        <div className="sidebar-logo">Talkit</div>
        <ul className="sidebar-nav">
          {tabs.map((tab) => (
            <li
              key={tab.id}
              className={activeTab === tab.id ? "active" : ""}
              onClick={() => setActiveTab(tab.id)}
            >
              {tab.label}
            </li>
          ))}
        </ul>
        <div className="status-bar">
          <div className={`status-dot ${isRecording ? "recording" : ""}`} />
          {isRecording ? "Recording..." : "Ready"}
        </div>
      </div>
      <div className="content">{renderPage()}</div>
    </>
  );
}

export default App;
