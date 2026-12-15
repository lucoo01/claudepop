import { ArrowDown, ArrowRight } from "lucide-react";
import type { Dictionary } from "@/content/types";
import { REPO } from "@/lib/site";
import { GithubIcon } from "./github-icon";
import { NotificationDemo } from "./notification-demo";

export function Hero({ dict }: { dict: Dictionary }) {
  return (
    <section className="hero">
      <div className="hero-orb hero-orb-a" aria-hidden="true" />
      <div className="hero-orb hero-orb-b" aria-hidden="true" />
      <div className="shell hero-grid">
        <div className="hero-copy">
          <p className="eyebrow hero-eyebrow">
            <span className="eyebrow-dot" />
            {dict.hero.eyebrow}
          </p>
          <h1>
            {dict.hero.titleLines.map((line) => (
              <span
                className={`hero-line${line.accent ? " gradient-text" : ""}`}
                key={line.text}
              >
                {line.text}
              </span>
            ))}
          </h1>
          <p className="hero-sub">{dict.hero.subtitle}</p>

          <div className="hero-actions">
            <a className="btn btn-primary" href="#install">
              {dict.hero.primaryCta}
              <ArrowRight size={17} />
            </a>
            <a
              className="btn btn-ghost"
              href={REPO}
              target="_blank"
              rel="noreferrer"
            >
              <GithubIcon size={16} />
              {dict.hero.secondaryCta}
            </a>
          </div>

          <p className="hero-meta">{dict.hero.meta}</p>
          <p className="hero-platform">{dict.hero.platform}</p>
        </div>

        <div className="hero-demo">
          <NotificationDemo dict={dict.demo} />
        </div>
      </div>

      <a className="hero-scroll" href="#problem">
        <span>{dict.hero.scroll}</span>
        <ArrowDown size={15} />
      </a>
    </section>
  );
}
