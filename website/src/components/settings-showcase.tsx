import type { Dictionary } from "@/content/types";
import { SectionHeading } from "./section-heading";

export function SettingsShowcase({ dict }: { dict: Dictionary }) {
  return (
    <section className="section settings-section" id="settings">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.settings.eyebrow}
          title={dict.settings.title}
          subtitle={dict.settings.subtitle}
        />

        <div className="settings-stage reveal">
          <div className="settings-glow" aria-hidden="true" />
          <div className="settings-window" aria-hidden="true">
            <div className="settings-titlebar">
              <span className="settings-logo">
                <i />
                <i />
                <i />
              </span>
              <span className="settings-window-title">Claudepop</span>
              <span className="settings-traffic">
                <i />
                <i />
                <i />
              </span>
            </div>

            <div className="settings-tabs">
              {dict.settings.tabs.map((tab, index) => (
                <span
                  className={index === 1 ? "is-active" : undefined}
                  key={tab}
                >
                  {tab}
                </span>
              ))}
            </div>

            <div className="settings-groups">
              {dict.settings.groups.map((group) => (
                <div className="settings-group" key={group.title}>
                  <p className="settings-group-title">{group.title}</p>
                  {group.rows.map((row) => {
                    const isBoolean = ["开", "关", "On", "Off"].includes(
                      row.hint,
                    );
                    return (
                      <div className="settings-row" key={row.label}>
                        <span>{row.label}</span>
                        <span className="settings-row-value">
                          {isBoolean ? null : (
                            <span className="settings-value">{row.hint}</span>
                          )}
                          {isBoolean ? (
                            <b
                              className={`settings-toggle ${row.on ? "is-on" : ""}`}
                            />
                          ) : null}
                        </span>
                      </div>
                    );
                  })}
                </div>
              ))}
            </div>
          </div>
        </div>

        <p className="settings-note reveal">{dict.settings.note}</p>
      </div>
    </section>
  );
}
