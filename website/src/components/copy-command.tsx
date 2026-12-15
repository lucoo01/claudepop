"use client";

import { Check, Copy, X } from "lucide-react";
import { useEffect, useState } from "react";

type CopyState = "idle" | "copied" | "failed";

export function CopyCommand({
  command,
  label,
  copy,
  copied,
  failed,
}: {
  command: string;
  label: string;
  copy: string;
  copied: string;
  failed: string;
}) {
  const [state, setState] = useState<CopyState>("idle");

  useEffect(() => {
    if (state === "idle") return;
    const id = window.setTimeout(() => setState("idle"), 2400);
    return () => window.clearTimeout(id);
  }, [state]);

  async function handleCopy() {
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(command);
      } else {
        const textarea = document.createElement("textarea");
        textarea.value = command;
        textarea.setAttribute("readonly", "");
        textarea.style.position = "fixed";
        textarea.style.opacity = "0";
        document.body.appendChild(textarea);
        try {
          textarea.select();
          const ok = document.execCommand("copy");
          if (!ok) throw new Error("copy failed");
        } finally {
          document.body.removeChild(textarea);
        }
      }
      setState("copied");
    } catch {
      setState("failed");
    }
  }

  return (
    <div className="code-panel">
      <div className="code-bar">
        <span className="code-dots" aria-hidden="true">
          <i />
          <i />
          <i />
        </span>
        <span className="code-label">{label}</span>
        <button type="button" className="copy-btn" onClick={handleCopy}>
          {state === "copied" ? (
            <Check size={14} />
          ) : state === "failed" ? (
            <X size={14} />
          ) : (
            <Copy size={14} />
          )}
          <span>
            {state === "copied"
              ? copied
              : state === "failed"
                ? failed
                : copy}
          </span>
        </button>
      </div>
      <pre className="code-body">
        <code>{command}</code>
      </pre>
      <span className="sr-only" aria-live="polite">
        {state === "copied" ? copied : state === "failed" ? failed : ""}
      </span>
    </div>
  );
}
