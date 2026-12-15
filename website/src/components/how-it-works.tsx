import type { Dictionary } from "@/content/types";
import { SectionHeading } from "./section-heading";

export function HowItWorks({ dict }: { dict: Dictionary }) {
  return (
    <section className="section how" id="how">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.how.eyebrow}
          title={dict.how.title}
          subtitle={dict.how.subtitle}
        />

        <div className="pipeline reveal">
          <div className="pipeline-line" aria-hidden="true">
            <span className="pipeline-pulse" />
          </div>
          {dict.how.steps.map((step) => (
            <article className="pipe-step" key={step.label}>
              <span className="pipe-node">{step.n}</span>
              <span className="pipe-label">{step.label}</span>
              <h3>{step.title}</h3>
              <p>{step.body}</p>
            </article>
          ))}
        </div>

        <p className="how-footnote reveal">{dict.how.footnote}</p>
      </div>
    </section>
  );
}
