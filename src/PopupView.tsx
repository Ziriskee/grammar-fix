import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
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
  /** N13: the correction was handed to the backend; shows "✓ Pasted". */
  const [pasted, setPasted] = useState(false);
  /** N13: clipboard failure while the popup stayed open — shown inline. */
  const [pasteError, setPasteError] = useState<string | null>(null);
  /** N11: the user's modification of the correction; null = not edited. */
  const [edited, setEdited] = useState<string | null>(null);
  /** N11: the corrected line is swapped for a textarea. */
  const [editing, setEditing] = useState(false);
  const pasteInFlight = useRef(false);
  /** Mirrors `error` so the window-level Enter handler never reads a stale value. */
  const errorRef = useRef(error);
  errorRef.current = error;
  /** Mirrors `edited` for the window-level Enter handler (N11). */
  const editedRef = useRef<string | null>(null);
  editedRef.current = edited;
  /** Mirrors `editing` for the window-level Esc/Enter handler (N11). */
  const editingRef = useRef(false);
  editingRef.current = editing;
  const buttonRef = useRef<HTMLButtonElement>(null);
  /**
   * N11: auto-hide timer controls, registered by the effect that owns the
   * timer (it lives in that closure). Editing pauses the countdown so a
   * mid-edit popup can't vanish under the user; exit resumes it.
   */
  const timerControls = useRef<{ pause: () => void; resume: () => void } | null>(
    null,
  );

  /** N11: swap the corrected line for the textarea (pausing auto-hide). */
  const enterEdit = useCallback(() => {
    if (pasteInFlight.current) return;
    timerControls.current?.pause();
    setEditing(true);
  }, []);

  /** N11: leave edit mode, keeping any modification, and resume auto-hide. */
  const exitEdit = useCallback(() => {
    setEditing(false);
    timerControls.current?.resume();
  }, []);

  const handlePaste = useCallback(async () => {
    // Reentrancy guard: Enter repeats, or Enter landing on the focused
    // button alongside a click, must deliver the correction exactly once.
    if (pasteInFlight.current) return;
    pasteInFlight.current = true;
    setPasteError(null);
    try {
      // Phase 1: clipboard + frozen paste target; the popup stays visible
      // so the "✓ Pasted" feedback can paint (N13). The N11 override is
      // only non-null when the user actually changed the text, so a stale
      // frontend copy never clobbers a fresher backend correction.
      await invoke("stage_paste", { edited: editedRef.current });
      setPasted(true);
      // Leave edit mode: the textarea must not outlive the feedback view.
      // Re-arm the auto-hide it paused — normally finish_paste hides the
      // popup first, but a hide failure must not leave it timerless.
      setEditing(false);
      timerControls.current?.resume();
      // Phase 2 after the feedback beat: backend hides the popup, restores
      // the capture target's focus and sends Ctrl+V.
      window.setTimeout(() => {
        void invoke("finish_paste").catch((err) => {
          console.error("Failed to deliver paste:", err);
        });
      }, 400);
    } catch (err) {
      // The backend writes the clipboard while the popup is still open, so
      // a failure here means the popup is visible: surface it.
      pasteInFlight.current = false;
      setPasteError(String(err));
    }
  }, []);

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

    // N11: expose pause/resume to the render scope so entering/leaving
    // edit mode can hold the countdown (registered every effect run,
    // cleared on teardown so a dead closure can never touch a timer).
    timerControls.current = {
      pause: clearHideTimer,
      resume: () => scheduleAutoHide(AUTO_HIDE_SUCCESS_MS),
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
          // Fresh capture: the popup may have been hidden without unmounting
          // (hide does not unmount React), so clear any previous paste state.
          setPasted(false);
          setPasteError(null);
          // N11: a new correction supersedes any in-progress edit.
          setEdited(null);
          setEditing(false);
          pasteInFlight.current = false;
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

    // Esc dismisses — unless an N11 edit is in progress, where the first
    // Esc leaves edit mode and only the second dismisses. Enter pastes (N4)
    // the current text (the N11 modification, if any) — or dismisses the
    // error view, so the whole popup is keyboard-only. preventDefault
    // suppresses the focused button's native Enter activation (and the
    // textarea's newline), keeping the paste on exactly one code path
    // (handlePaste). Click-outside dismisses via window blur (clicking
    // another window unfocuses the popup; clicking a button inside does
    // not blur — same window — so paste still works).
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (editingRef.current) {
          exitEdit();
          return;
        }
        dismissPopup();
        return;
      }
      if (e.key === "Enter" && !e.repeat) {
        e.preventDefault();
        if (errorRef.current) {
          dismissPopup();
          return;
        }
        // Enter on the corrected line enters edit mode instead of pasting;
        // everywhere else (textarea included) it pastes.
        const target = e.target as HTMLElement | null;
        if (!editingRef.current && target?.hasAttribute("data-edit-trigger")) {
          enterEdit();
          return;
        }
        void handlePaste();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    window.addEventListener("blur", dismissPopup);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
      window.removeEventListener("blur", dismissPopup);
      clearHideTimer();
      timerControls.current = null;
      void unlisten.then((f) => f());
    };
  }, [handlePaste]);

  // N4: keep the Paste button focused whenever the success view is up, so
  // Space/Enter work without a click. Runs after every commit that shows
  // the button (initial load and each `correction-updated` refetch), and
  // after leaving N11 edit mode (the textarea's unmount drops focus).
  useEffect(() => {
    if (!loading && !error && !editing) {
      buttonRef.current?.focus();
    }
  }, [loading, error, editing]);

  const handleDismiss = async () => {
    try {
      await invoke("dismiss_popup");
    } catch (err) {
      console.error("Failed to dismiss popup:", err);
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

  /** N11: what the popup would paste — the modification, or the stored correction. */
  const displayText = edited ?? corrected;
  // An empty edit would delete the selection on paste: block the button
  // (the backend refuses it too, as defence in depth).
  const editIsEmpty = edited !== null && edited.trim() === "";

  return (
    <div
      style={{
        // The edit view drops the original line, so tighter padding keeps
        // the whole form inside the fixed 350x120 popup window.
        padding: editing ? "0.75rem" : "1rem",
        backgroundColor: "#fff",
        border: "1px solid #ccc",
        borderRadius: "8px",
        boxShadow: "0 4px 12px rgba(0,0,0,0.15)",
        fontFamily: "system-ui",
      }}
    >
      {!editing && (
        <p style={{ margin: 0, fontSize: "0.85rem", color: "#666" }}>
          <s>{original.length > 40 ? original.slice(0, 40) + "..." : original}</s>
        </p>
      )}
      {editing ? (
        <textarea
          value={displayText}
          onChange={(e) => setEdited(e.target.value)}
          rows={2}
          autoFocus
          aria-label="Edit correction"
          style={{
            display: "block",
            width: "100%",
            boxSizing: "border-box",
            margin: "0 0 0.5rem",
            padding: "0.25rem 0.375rem",
            font: "inherit",
            fontSize: "0.9rem",
            lineHeight: 1.4,
            color: "#111",
            backgroundColor: "#fff",
            border: "1px solid #0056b3",
            borderRadius: "4px",
            resize: "none",
          }}
        />
      ) : (
        <button
          data-edit-trigger=""
          onClick={enterEdit}
          disabled={pasted}
          title="Click to edit before pasting"
          style={{
            display: "block",
            width: "100%",
            margin: "0.25rem 0 0.75rem",
            padding: 0,
            border: "none",
            background: "transparent",
            textAlign: "left",
            font: "inherit",
            fontSize: "1rem",
            fontWeight: 600,
            color: "#111",
            cursor: pasted ? "default" : "text",
          }}
        >
          {renderHighlightedCorrected(original, displayText)}
          {!pasted && (
            <span
              aria-hidden="true"
              style={{ fontSize: "0.7rem", color: "#999", marginLeft: 6 }}
            >
              ✎
            </span>
          )}
        </button>
      )}
      <button
        ref={buttonRef}
        onClick={handlePaste}
        disabled={pasted || editIsEmpty}
        style={{
          width: "100%",
          padding: "0.5rem",
          backgroundColor: pasted ? "#2e7d32" : "#0056b3",
          color: "#fff",
          border: "none",
          borderRadius: "4px",
          cursor: pasted || editIsEmpty ? "default" : "pointer",
          fontWeight: "600",
          opacity: editIsEmpty && !pasted ? 0.5 : 1,
        }}
      >
        {pasted ? "✓ Pasted" : "Paste Correction"}
      </button>
      {pasteError && (
        <p
          style={{
            margin: "0.5rem 0 0",
            fontSize: "0.8rem",
            color: "#c62828",
          }}
        >
          Paste failed: {pasteError}
        </p>
      )}
    </div>
  );
}
