import { useState, useEffect, useRef } from "react";

interface HotkeyInputProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
}

export function HotkeyInput({ label, value, onChange }: HotkeyInputProps) {
  const [isRecording, setIsRecording] = useState(false);
  const [displayValue, setDisplayValue] = useState(value);
  const recordRef = useRef(false);

  useEffect(() => {
    setDisplayValue(value);
  }, [value]);

  useEffect(() => {
    recordRef.current = isRecording;
  }, [isRecording]);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (!recordRef.current) return;

      // Prevent browser shortcuts (like Ctrl+R) while recording
      e.preventDefault();
      e.stopPropagation();

      const keys: string[] = [];
      if (e.ctrlKey) keys.push("ctrl");
      if (e.altKey) keys.push("alt");
      if (e.shiftKey) keys.push("shift");
      if (e.metaKey) keys.push("super"); // Windows key

      let mainKey = e.key.toLowerCase();

      // If only modifiers are pressed so far, show them with ellipsis
      if (["control", "alt", "shift", "meta"].includes(mainKey)) {
        setDisplayValue(keys.join("+") + "...");
        return;
      }

      // Normalize specific keys
      if (mainKey === " ") mainKey = "space";

      keys.push(mainKey);
      const shortcut = keys.join("+");

      setDisplayValue(shortcut);
      onChange(shortcut);
      setIsRecording(false);
    };

    // Use capture phase to intercept before browser handles them
    window.addEventListener("keydown", handleKeyDown, true);
    return () => window.removeEventListener("keydown", handleKeyDown, true);
  }, [onChange]);

  return (
    <div style={{ marginBottom: "1.5rem" }}>
      <label
        style={{
          display: "block",
          marginBottom: "0.5rem",
          fontWeight: "600",
          fontSize: "0.9rem",
          color: "#333",
        }}
      >
        {label}
      </label>
      <button
        type="button"
        onClick={() => setIsRecording(!isRecording)}
        style={{
          padding: "0.6rem 1rem",
          border: isRecording ? "2px solid #0056b3" : "1px solid #ccc",
          borderRadius: "6px",
          backgroundColor: isRecording ? "#f0f8ff" : "#fff",
          cursor: "pointer",
          width: "220px",
          textAlign: "center",
          fontFamily: "monospace",
          fontSize: "1rem",
          color: "#111",
        }}
      >
        {isRecording ? displayValue || "Press keys..." : displayValue}
      </button>
      {isRecording && (
        <p style={{ fontSize: "0.8rem", color: "#666", marginTop: "0.25rem" }}>
          Press your desired shortcut. Click again to cancel.
        </p>
      )}
    </div>
  );
}
                