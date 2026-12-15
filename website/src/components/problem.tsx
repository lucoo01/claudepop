import type { Dictionary } from "@/content/types";
import { SectionHeading } from "./section-heading";

export function Problem({ dict }: { dict: Dictionary }) {
  return (
    <section className="section problem" id="problem">
      <div className="shell">
        <SectionHeading
          eyebrow={dict.problem.eyebrow}
          title={dict.problem.title}
          subtitle={dict.problem.subtitle}
        />
        <div className="problem-grid">
          {dict.problem.items.map((item, index) => (
            <article className="problem-card reveal" key={item.title}>
              <span className="problem-index">
                {String(index + 1).padStart(2, "0")}
              </span>
              <h3>{item.title}</h3>
              <p>{item.body}</p>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
