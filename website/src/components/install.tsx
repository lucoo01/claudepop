import { ArrowUpRight, Download, Terminal } from "lucide-react";
import type { Dictionary } from "@/content/types";
import {
  DIRECT_DOWNLOAD,
  INSTALL_COMMAND,
  RELEASES,
} from "@/lib/site";
import { CopyCommand } from "./copy-command";
import { SectionHeading } from "./section-heading";

export function Install({ dict }: { dict: Dictionary }) {
  return (
    <section className="section install" id="install">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.install.eyebrow}
          title={dict.install.title}
          subtitle={dict.install.subtitle}
        />

        <div className="install-grid">
          <div className="install-left">
            <ol className="install-steps">
              {dict.install.steps.map((step, index) => (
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
              <p className="aside-label">{dict.install.directLabel}</p>
              <a
                className="download-link"
                href={DIRECT_DOWNLOAD}
                target="_blank"
                rel="noreferrer"
              >
                <Download size={16} />
                <span>
                  <strong>{dict.install.direct}</strong>
                  <em>{dict.install.directNote}</em>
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
              command={INSTALL_COMMAND}
              label={dict.install.commandLabel}
              copy={dict.install.copy}
              copied={dict.install.copied}
              failed={dict.install.copyFailed}
            />

            <p className="install-note">
              <Terminal size={14} />
              {dict.install.note}
            </p>
            <p className="install-pin">{dict.install.pin}</p>

            <div className="uninstall">
              <p className="uninstall-label">{dict.install.uninstallLabel}</p>
              <ul>
                {dict.install.uninstall.map((item) => {
                  const [command, ...rest] = item.split(" — ");
                  return (
                    <li key={item}>
                      <code>{command}</code>
                      {rest.length ? (
                        <span> — {rest.join(" — ")}</span>
                      ) : null}
                    </li>
                  );
                })}
              </ul>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
