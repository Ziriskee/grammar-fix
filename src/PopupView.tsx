import { useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** Auto-hide delay for the success (correction) view. */
const AUTO_HIDE_SUCCESS_MS = 30_000;
/** Auto-hide delay for the error view. */
const AUTO_HIDE_ERROR_MS = 8_000;

interface WordToken {
  text: string;
  /** JS string index (UTF-16 code units) where the word starts. */
  start: number;
}

/** Split into whitespace-delimited word tokens, keeping their offsets. */
function tokenizeWords(text: string): WordToken[] {
  const tokens: WordToken[] = [];
  const re = /\S+/g;
  let match: RegExpExecArray | null;
  while ((match = re.exec(text)) !== null) {
    tokens.push({ text: match[0], start: match.index });
  }
  return tokens;
}

/**
 * Character ranges in `corrected` whose words are not part of the longest
 * common subsequence with `original`'s words — i.e. inserted or replaced
 * words. Hand-rolled LCS over word tokens (popup texts are short; no diff
 * dependency needed). For very long selections the quadratic DP is skipped
 * and nothing is highlighted, rather than janking the popup.
 */
function changedWordRanges(
  original: string,
  corrected: string,
): Array<{ start: number; end: number }> {
  const a = tokenizeWords(original);
  const b = tokenizeWords(corrected);
  if (b.length === 0) {
    return [];
  }
  if (a.length === 0) {
    // Everything in `corrected` is an insertion.
    return b.map((t) => ({ start: t.start, end: t.start + t.text.length }));
  }
  if (a.length * b.length > 250_000) {
    return [];
  }

  // dp[i][j] = LCS length of a[..i] and b[..j].
  const dp: number[][] = Array.from({ length: a.length + 1 }, () =>
    Array<number>(b.length + 1).fill(0),
  );
  for (let i = 1; i <= a.length; i++) {
    for (let j = 1; j <= b.length; j++) {
      dp[i][j] =
        a[i - 1].text === b[j - 1].text
          ? dp[i - 1][j - 1] + 1
          : Math.max(dp[i - 1][j], dp[i][j - 1]);
    }
  }

  // Backtrack to find which corrected words are matched (unchanged).
  const matchedB = new Set<number>();
  let i = a.length;
  let j = b.length;
  while (i > 0 && j > 0) {
    if (a[i - 1].text === b[j - 1].text) {
      matchedB.add(j - 1);
      i--;
      j--;
    } else if (dp[i - 1][j] >= dp[i][j - 1]) {
      i--;
    } else {
      j--;
    }
  }

  return b
    .filter((_, idx) => !matchedB.has(idx))
    .map((t) => ({ start: t.start, end: t.start + t.text.length }));
}

/** Render `corrected` (with the popup's existing 40-char truncation),
 * highlighting inserted/replaced words in green. */
function renderHighlightedCorrected(
  original: string,
  corrected: string,
): ReactNode {
  const truncated = corrected.length > 40;
  const visible = truncated ? corrected.slice(0, 40) : corrected;
  const ranges = changedWordRanges(original, corrected);

  const highlighted = new Array<boolean>(visible.length).fill(false);
  for (const range of ranges) {
    const from = Math.max(0, range.start);
    const to = Math.min(range.end, visible.length);
    for (let k = from; k < to; k++) {
      highlighted[k] = true;
    }
  }

  const chunks: ReactNode[] = [];
  let chunkStart = 0;
  for (let k = 1; k <= visible.length; k++) {
    if (k === visible.length || highlighted[k] !== highlighted[chunkStart]) {
      const text = visible.slice(chunkStart, k);
      chunks.push(
        highlighted[chunkStart] ? (
          <span
            key={chunkStart}
            style={{
              backgroundColor: "#e8f5e9",
              color: "#2e7d32",
              borderRadius: "2px",
              fontWeight: "600",
            }}
          >
            {text}
          </span>
        ) : (
          <span key={chunkStart}>{text}</span>
        ),
      );
      chunkStart = k;
    }
  }
  if (truncated) {
    chunks.push(<span key="ellipsis">...</span>);
  }
  return <>{chunks}</>;
}

export function PopupView() {
  const [original, setOriginal] = useState("");
  const [corrected, setCorrected] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let hideTimer: ReturnType<typeof setTimeout> | undefined;

    const clearHideTimer = () => {
      if (hideTimer !== undefined) {
        clearTimeout(hideTimer);
        hideTimer = undefined;
      }
    };

    const dismissPopup = () => {
      clearHideTimer();
      void invoke("dismiss_popup").catch((err) => {
        console.error("Failed to dismiss popup:", err);
      });
    };

    // (Re)set the auto-hide timer; called whenever fresh data arrives.
    const scheduleAutoHide = (delayMs: number) => {
      clearHideTimer();
      hideTimer = setTimeout(dismissPopup, delayMs);
    };

    const loadCorrection = () => {
      invoke<{ original: string; corrected: string; error: string | null }>(
        "get_correction_data",
      )
        .then((data) => {
          // setState only inside this async callback (never synchronously
          // in the effect body).
          setOriginal(data.original);
          setCorrected(data.corrected);
          setError(data.error);
          setLoading(false);
          scheduleAutoHide(data.error ? AUTO_HIDE_ERROR_MS : AUTO_HIDE_SUCCESS_MS);
        })
        .catch((err) => {
          console.error("Failed to get correction data:", err);
          setLoading(false);
        });
    };

    // Initial-mount fetch (covers the very first show, including the race
    // where the backend emits before this listener is registered).
    loadCorrection();

    // Hiding a Tauri window does not unmount React, so on the 2nd+ capture
    // this component never remounts — refetch whenever the backend stores a
    // new correction/error and emits "correction-updated".
    const unlisten = listen("correction-updated", () => {
      loadCorrection();
    });

    // Esc dismisses. Click-outside dismisses via window blur (clicking
    // another window unfocuses the popup; clicking the Paste button does
    // not blur — same window — so paste still works).
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        dismissPopup();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    window.addEventListener("blur", dismissPopup);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
      window.removeEventListener("blur", dismissPopup);
      clearHideTimer();
      void unlisten.then((f) => f());
    };
  }, []);

  const handleDismiss = async () => {
    try {
      await invoke("dismiss_popup");
    } catch (err) {
      console.error("Failed to dismiss popup:", err);
    }
  };

  const handlePaste = async () => {
    try {
      await invoke("apply_correction_and_paste");
    } catch (err) {
      console.error(err);
    }
  };

  if (loading) return null;

  if (error) {
    return (
      <div
        style={{
          padding: "1rem",
          backgroundColor: "#ffebee",
          border: "1px solid #c62828",
          borderRadius: "8px",
          boxShadow: "0 4px 12px rgba(0,0,0,0.15)",
          fontFamily: "system-ui",
        }}
      >
        <p
          style={{
            margin: "0 0 0.75rem",
            fontSize: "0.9rem",
            fontWeight: "600",
            color: "#c62828",
          }}
        >
          {error}
        </p>
        <button
          onClick={handleDismiss}
          style={{
            padding: "0.5rem 1rem",
            backgroundColor: "#c62828",
            color: "#fff",
            border: "none",
            borderRadius: "4px",
            cursor: "pointer",
            fontWeight: "600",
          }}
        >
          Dismiss
        </button>
      </div>
    );
  }

  return (
    <div
      style={{
        padding: "1rem",
        backgroundColor: "#fff",
        border: "1px solid #ccc",
        borderRadius: "8px",
        boxShadow: "0 4px 12px rgba(0,0,0,0.15)",
        fontFamily: "system-ui",
      }}
    >
      <p style={{ margin: 0, fontSize: "0.85rem", color: "#666" }}>
        <s>{original.length > 40 ? original.slice(0, 40) + "..." : original}</s>
      </p>
      <p
        style={{
          margin: "0.25rem 0 0.75rem",
          fontSize: "1rem",
          fontWeight: "600",
          color: "#111",
        }}
      >
        {renderHighlightedCorrected(original, corrected)}
      </p>
      <button
        onClick={handlePaste}
        style={{
          width: "100%",
          padding: "0.5rem",
          backgroundColor: "#0056b3",
          color: "#fff",
          border: "none",
          borderRadius: "4px",
          cursor: "pointer",
          fontWeight: "600",
        }}
      >
        Paste Correction
      </button>
    </div>
  );
}
