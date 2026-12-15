import { ArrowUpRight } from "lucide-react";
import type { Dictionary } from "@/content/types";
import { ISSUES } from "@/lib/site";
import { SectionHeading } from "./section-heading";

export function Faq({ dict }: { dict: Dictionary }) {
  return (
    <section className="section faq" id="faq">
      <div className="shell faq-grid">
        <div className="faq-head">
          <SectionHeading
            eyebrow={dict.faq.eyebrow}
            title={dict.faq.title}
            subtitle={dict.faq.subtitle}
          />
          <div className="faq-aside reveal">
            <p className="faq-aside-title">{dict.faq.moreTitle}</p>
            <p>{dict.faq.moreBody}</p>
            <a href={ISSUES} target="_blank" rel="noreferrer">
              {dict.faq.moreCta}
              <ArrowUpRight size={13} />
            </a>
          </div>
        </div>

        <div className="faq-list">
          {dict.faq.items.map((item) => (
            <details className="faq-item reveal" key={item.q}>
              <summary>
                <span>{item.q}</span>
                <span className="faq-plus" aria-hidden="true">
                  +
                </span>
              </summary>
              <p>{item.a}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}
