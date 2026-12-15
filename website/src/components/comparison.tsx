import type { Dictionary } from "@/content/types";
import { SectionHeading } from "./section-heading";

export function Comparison({ dict }: { dict: Dictionary }) {
  return (
    <section className="section comparison" id="comparison">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.comparison.eyebrow}
          title={dict.comparison.title}
          subtitle={dict.comparison.subtitle}
        />

        <div className="compare reveal">
          <div className="compare-head" aria-hidden="true">
            <span />
            <span>{dict.comparison.system}</span>
            <span className="compare-brand">{dict.comparison.claudepop}</span>
          </div>

          {dict.comparison.rows.map((row) => (
            <div className="compare-row" key={row.label}>
              <span className="compare-label">{row.label}</span>
              <span className="compare-value compare-system">
                <span className="compare-mobile-label">
                  {dict.comparison.system}
                </span>
                {row.system}
              </span>
              <span className="compare-value compare-claudepop">
                <span className="compare-mobile-label">
                  {dict.comparison.claudepop}
                </span>
                {row.claudepop}
              </span>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
