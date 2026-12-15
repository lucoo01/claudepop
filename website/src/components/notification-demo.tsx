"use client";

import { Pause, Play, RotateCcw, X } from "lucide-react";
import { useEffect, useState, useSyncExternalStore } from "react";
import type { Corner, DemoCopy } from "@/content/types";

const CORNERS: { key: Corner; glyph: string }[] = [
  { key: "top-left", glyph: "↖" },
  { key: "top-right", glyph: "↗" },
  { key: "bottom-left", glyph: "↙" },
  { key: "bottom-right", glyph: "↘" },
];

const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

function subscribeReducedMotion(callback: () => void) {
  const media = window.matchMedia(REDUCED_MOTION_QUERY);
  media.addEventListener("change", callback);
  return () => media.removeEventListener("change", callback);
}

function getReducedMotion() {
  return window.matchMedia(REDUCED_MOTION_QUERY).matches;
}

function usePrefersReducedMotion() {
  return useSyncExternalStore(
    subscribeReducedMotion,
    getReducedMotion,
    () => false,
  );
}

export function NotificationDemo({ dict }: { dict: DemoCopy }) {
  const [mode, setMode] = useState<"info" | "action">("info");
  const [corner, setCorner] = useState<Corner>("bottom-right");
  const [playing, setPlaying] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const reduced = usePrefersReducedMotion();
  const isPlaying = playing && !reduced;

  useEffect(() => {
    if (!isPlaying) return;
    const id = window.setInterval(() => {
      setMode((current) => (current === "info" ? "action" : "info"));
      setDismissed(false);
      setExpanded(false);
    }, 6000);
    return () => window.clearInterval(id);
  }, [isPlaying]);

  function chooseMode(next: "info" | "action") {
    setMode(next);
    setDismissed(false);
    setExpanded(false);
    setPlaying(false);
  }

  function chooseCorner(next: Corner) {
    setCorner(next);
    setDismissed(false);
  }

  const isInfo = mode === "info";

  return (
    <div className="demo">
      <div className="demo-topbar">
        <span className="demo-badge">
          <span className="live-dot" aria-hidden="true" />
          {dict.label}
        </span>
        <div className="demo-tabs" role="group" aria-label={dict.label}>
          <button
            type="button"
            aria-pressed={isInfo}
            onClick={() => chooseMode("info")}
          >
            {dict.info}
          </button>
          <button
            type="button"
            aria-pressed={!isInfo}
            onClick={() => chooseMode("action")}
          >
            {dict.action}
          </button>
        </div>
      </div>

      <div className="demo-subbar">
        <div className="demo-corners" role="group" aria-label={dict.cornerLabel}>
          <span className="demo-corner-label">{dict.cornerLabel}</span>
          {CORNERS.map((item) => (
            <button
              key={item.key}
              type="button"
              aria-pressed={corner === item.key}
              aria-label={`${dict.corners[item.key]} ${item.glyph}`}
              title={dict.corners[item.key]}
              onClick={() => chooseCorner(item.key)}
            >
              {item.glyph}
            </button>
          ))}
        </div>

        {!reduced ? (
          <button
            type="button"
            className="demo-play"
            aria-pressed={isPlaying}
            onClick={() => setPlaying((value) => !value)}
          >
            {isPlaying ? <Pause size={13} /> : <Play size={13} />}
            <span>{isPlaying ? dict.pause : dict.play}</span>
          </button>
        ) : null}
      </div>

      <div className={`demo-stage demo-corner-${corner}`}>
        <div className="demo-grid" aria-hidden="true" />

        <div className="demo-terminal" aria-hidden="true">
          <div className="terminal-bar">
            <span className="terminal-dot is-red" />
            <span className="terminal-dot is-yellow" />
            <span className="terminal-dot is-green" />
            <span className="terminal-title">{dict.terminalTitle}</span>
          </div>
          <div className="terminal-body">
            {dict.terminalLines.map((line, index) => (
              <span
                key={`${line}-${index}`}
                className={line.startsWith("$") ? "is-cmd" : undefined}
              >
                {line}
              </span>
            ))}
            <span className="terminal-caret" />
          </div>
        </div>

        {isInfo ? (
          <div className="demo-stack">
            <article className="cp-card cp-info">
              <span className="cp-stripe" aria-hidden="true" />
              <div className="cp-head">
                <span className="cp-dot" aria-hidden="true" />
                <span className="cp-title">{dict.infoTitle}</span>
                <button
                  type="button"
                  className="cp-close"
                  aria-label={dict.dismiss}
                  onClick={() => setDismissed(true)}
                >
                  <X size={13} />
                </button>
              </div>
              <p className="cp-body">{dict.infoBody}</p>
              <p className="cp-sub">{dict.infoSub}</p>
            </article>

            <article
              className={`cp-card cp-info cp-md ${expanded ? "is-expanded" : ""}`}
            >
              <span className="cp-stripe" aria-hidden="true" />
              <div className="cp-head">
                <span className="cp-dot" aria-hidden="true" />
                <span className="cp-title">{dict.markdownTitle}</span>
                <button
                  type="button"
                  className="cp-close"
                  aria-label={dict.dismiss}
                  onClick={() => setDismissed(true)}
                >
                  <X size={13} />
                </button>
              </div>
              <div className="cp-body cp-markdown">
                <p>{dict.markdownLead}</p>
                <ul>
                  {dict.markdownBullets.map((bullet) => (
                    <li key={bullet}>{bullet}</li>
                  ))}
                </ul>
                <p>{dict.markdownResult}</p>
                {expanded ? <p>{dict.markdownMore}</p> : null}
              </div>
              <div className="cp-foot">
                <span className="cp-sub">{dict.infoSub}</span>
                <button
                  type="button"
                  className="cp-toggle"
                  aria-expanded={expanded}
                  onClick={() => setExpanded((value) => !value)}
                >
                  {expanded ? dict.collapse : dict.expand}
                </button>
              </div>
            </article>
          </div>
        ) : (
          <div className="demo-center">
            <article className="cp-card cp-action">
              <span className="cp-stripe is-action" aria-hidden="true" />
              <div className="cp-head">
                <span className="cp-dot is-action" aria-hidden="true" />
                <span className="cp-title">{dict.actionTitle}</span>
                <button
                  type="button"
                  className="cp-close"
                  aria-label={dict.dismiss}
                  onClick={() => setDismissed(true)}
                >
                  <X size={13} />
                </button>
              </div>
              <p className="cp-body">{dict.actionBody}</p>
              <p className="cp-sub">{dict.actionSub}</p>
              <div className="cp-actions">
                <button
                  type="button"
                  className="cp-btn is-primary"
                  onClick={() => setDismissed(true)}
                >
                  {dict.focus}
                </button>
                <button
                  type="button"
                  className="cp-btn"
                  onClick={() => setDismissed(true)}
                >
                  {dict.dismiss}
                </button>
              </div>
              <p className="cp-hint">{dict.actionHint}</p>
            </article>
          </div>
        )}

        {dismissed ? (
          <div className="demo-empty">
            <button type="button" onClick={() => setDismissed(false)}>
              <RotateCcw size={13} />
              {dict.reset}
            </button>
          </div>
        ) : null}
      </div>
    </div>
  );
}
