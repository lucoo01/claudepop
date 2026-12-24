import type { Dictionary, FeatureVisual } from "@/content/types";
import { SectionHeading } from "./section-heading";

function Visual({ type }: { type: FeatureVisual }) {
  switch (type) {
    case "cards":
      return (
        <div className="fv fv-cards" aria-hidden="true">
          <div className="fv-mini-card">
            <span className="fv-mini-head">
              <span className="fv-status-icon">
                <svg viewBox="0 0 24 24">
                  <path d="M5 12.5l4.2 4.2L19 7.5" />
                </svg>
              </span>
              <span className="fv-chip">claudepop</span>
            </span>
            <span className="fv-title">Refactor complete</span>
            <span className="fv-line w-80" />
            <span className="fv-line w-55" />
          </div>
          <div className="fv-mini-card is-action">
            <span className="fv-mini-head">
              <span className="fv-status-icon">
                <svg viewBox="0 0 24 24">
                  <path d="M12 6.5v6.8" />
                  <path d="M12 17.4h.01" />
                </svg>
              </span>
              <span className="fv-chip">api-gateway</span>
            </span>
            <span className="fv-title">Permission needed</span>
            <span className="fv-line w-70" />
            <span className="fv-actions">
              <i />
            </span>
          </div>
        </div>
      );

    case "title":
      return (
        <div className="fv fv-title" aria-hidden="true">
          <span className="fv-chip">claudepop</span>
          <span className="fv-title-big">Fix null pointers in enrich.rs</span>
          <span className="fv-status">
            <i />
            Replied
          </span>
        </div>
      );

    case "markdown":
      return (
        <div className="fv fv-markdown" aria-hidden="true">
          <span className="fv-line w-80" />
          <span className="fv-line w-65" />
          <span className="fv-bullet">
            <i />
            pipe.rs — frame protocol
          </span>
          <span className="fv-bullet">
            <i />
            rules.rs — dedupe rules
          </span>
          <span className="fv-expand">Expand</span>
        </div>
      );

    case "rules":
      return (
        <div className="fv fv-rules" aria-hidden="true">
          {["Fullscreen", "Focus Assist", "Quiet hours", "Muted project"].map(
            (label) => (
              <span className="fv-rule" key={label}>
                <i />
                {label}
                <b className="fv-toggle" />
              </span>
            ),
          )}
        </div>
      );

    case "sessions":
      return (
        <div className="fv fv-sessions" aria-hidden="true">
          <span className="fv-session is-active">
            <i />
            claudepop
            <em>waiting</em>
          </span>
          <span className="fv-session">
            <i />
            docs
            <em>working</em>
          </span>
          <span className="fv-session">
            <i />
            api
            <em>done</em>
          </span>
        </div>
      );

    case "position":
      return (
        <div className="fv fv-position" aria-hidden="true">
          <div className="fv-monitor">
            <span className="fv-corner tl" />
            <span className="fv-corner tr" />
            <span className="fv-corner bl" />
            <span className="fv-corner br is-active" />
            <span className="fv-mini-card is-corner">
              <span className="fv-status-icon">
                <svg viewBox="0 0 24 24">
                  <path d="M5 12.5l4.2 4.2L19 7.5" />
                </svg>
              </span>
              <span className="fv-line w-70" />
              <span className="fv-line w-45" />
            </span>
          </div>
        </div>
      );

    case "history":
      return (
        <div className="fv fv-history" aria-hidden="true">
          <span className="fv-search">
            <i />
            Search title, body or project
          </span>
          {[
            { time: "14:02", project: "claudepop", label: "Refactor complete", action: false },
            { time: "13:47", project: "api", label: "Permission needed", action: true },
            { time: "11:20", project: "docs", label: "Tests passed", action: false },
          ].map((row) => (
            <span className="fv-entry" key={row.time}>
              <time>{row.time}</time>
              <b className="fv-chip">{row.project}</b>
              <em className={row.action ? "is-action" : undefined}>
                {row.label}
              </em>
            </span>
          ))}
        </div>
      );

    case "project":
      return (
        <div className="fv fv-project" aria-hidden="true">
          {[
            { project: "claudepop", tags: ["6 s", "Feishu"] },
            { project: "docs", tags: ["Muted"] },
            { project: "api", tags: ["30 s", "WeCom"] },
            { project: "web", tags: ["Default"] },
          ].map((row) => (
            <span className="fv-prow" key={row.project}>
              <b className="fv-chip">{row.project}</b>
              {row.tags.map((tag) => (
                <i
                  className={tag === "Muted" ? "fv-tag is-muted" : "fv-tag"}
                  key={tag}
                >
                  {tag}
                </i>
              ))}
            </span>
          ))}
        </div>
      );

    case "update":
      return (
        <div className="fv fv-update" aria-hidden="true">
          <span className="fv-version">v0.4.0</span>
          <span className="fv-arrow">→</span>
          <span className="fv-version is-new">v0.5.1</span>
          <span className="fv-update-btn">Update now</span>
        </div>
      );
  }
}

export function Features({ dict }: { dict: Dictionary }) {
  return (
    <section className="section features" id="features">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.features.eyebrow}
          title={dict.features.title}
          subtitle={dict.features.subtitle}
        />
        <div className="feature-grid">
          {dict.features.items.map((item) => (
            <article
              className={`feature-card feature-${item.visual} reveal`}
              key={item.title}
            >
              <div className="feature-visual">
                <Visual type={item.visual} />
              </div>
              <p className="feature-kicker">{item.kicker}</p>
              <h3>{item.title}</h3>
              <p>{item.body}</p>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
