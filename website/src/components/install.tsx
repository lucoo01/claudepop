"use client";

import { ArrowUpRight, Download, Terminal } from "lucide-react";
import { useState, useSyncExternalStore } from "react";
import type { Dictionary } from "@/content/types";
import {
  DIRECT_DOWNLOAD,
  DIRECT_DOWNLOAD_MAC,
  INSTALL_COMMAND,
  INSTALL_COMMAND_MAC,
  RELEASES,
} from "@/lib/site";
import { CopyCommand } from "./copy-command";
import { SectionHeading } from "./section-heading";

type Platform = "windows" | "macos";

// The visitor's OS never changes, so there is nothing to subscribe to.
const subscribeToNothing = () => () => {};
const readsMac = () => /Macintosh/.test(navigator.userAgent);
// Static HTML is built once for everyone, so it always starts on Windows;
// React re-renders Mac visitors with their platform right after hydration.
const serverSaysWindows = () => false;

export function Install({ dict }: { dict: Dictionary }) {
  const macVisitor = useSyncExternalStore(
    subscribeToNothing,
    readsMac,
    serverSaysWindows,
  );
  // Null until the visitor picks a platform for themselves.
  const [picked, setPicked] = useState<Platform | null>(null);
  const platform: Platform =
    picked ?? (macVisitor ? "macos" : "windows");
  const onMac = platform === "macos";
  const mac = dict.installMac;
  const steps = onMac ? mac.steps : dict.install.steps;

  return (
    <section className="section install" id="install">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.install.eyebrow}
          title={dict.install.title}
          subtitle={dict.install.subtitle}
        />

        <div className="install-platform" role="group" aria-label={dict.install.platformLabel}>
          <button
            type="button"
            aria-pressed={!onMac}
            onClick={() => setPicked("windows")}
          >
            Windows
          </button>
          <button
            type="button"
            aria-pressed={onMac}
            onClick={() => setPicked("macos")}
          >
            macOS
          </button>
        </div>

        <div className="install-grid">
          <div className="install-left">
            <ol className="install-steps">
              {steps.map((step, index) => (
                <li className="reveal" key={step.title}>
                  <span className="install-num">
                    {String(index + 1).padStart(2, "0")}
                  </span>
                  <div>
                    <h3>{step.title}</h3>
                    <p>{step.body}</p>
                  </div>
                </li>
              ))}
            </ol>

            <div className="install-aside reveal">
              <p className="aside-label">
                {onMac ? mac.directLabel : dict.install.directLabel}
              </p>
              <a
                className="download-link"
                href={onMac ? DIRECT_DOWNLOAD_MAC : DIRECT_DOWNLOAD}
                target="_blank"
                rel="noreferrer"
              >
                <Download size={16} />
                <span>
                  <strong>{onMac ? mac.direct : dict.install.direct}</strong>
                  <em>{onMac ? mac.directNote : dict.install.directNote}</em>
                </span>
              </a>
              <a
                className="text-link"
                href={RELEASES}
                target="_blank"
                rel="noreferrer"
              >
                {dict.install.allReleases}
                <ArrowUpRight size={14} />
              </a>
            </div>
          </div>

          <div className="install-right reveal">
            <CopyCommand
              command={onMac ? INSTALL_COMMAND_MAC : INSTALL_COMMAND}
              label={onMac ? mac.commandLabel : dict.install.commandLabel}
              copy={dict.install.copy}
              copied={dict.install.copied}
              failed={dict.install.copyFailed}
            />

            <p className="install-note">
              <Terminal size={14} />
              {dict.install.note}
            </p>
            <p className="install-pin">
              {onMac ? mac.pin : dict.install.pin}
            </p>

            <div className="uninstall">
              <p className="uninstall-label">{dict.install.uninstallLabel}</p>
              <ul>
                {(onMac ? mac.uninstall : dict.install.uninstall).map(
                  (item) => {
                    const [command, ...rest] = item.split(" — ");
                    return (
                      <li key={item}>
                        <code>{command}</code>
                        {rest.length ? (
                          <span> — {rest.join(" — ")}</span>
                        ) : null}
                      </li>
                    );
                  },
                )}
              </ul>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
