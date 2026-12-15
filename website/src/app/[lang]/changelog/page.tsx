import type { Metadata } from "next";
import { ArrowLeft, ArrowUpRight } from "lucide-react";
import { notFound } from "next/navigation";
import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
import { releases } from "@/content/changelog";
import {
  buildPageMetadata,
  getDictionary,
  isLang,
  localizedPath,
} from "@/lib/i18n";

export async function generateMetadata({
  params,
}: {
  params: Promise<{ lang: string }>;
}): Promise<Metadata> {
  const { lang: raw } = await params;
  const lang = isLang(raw) ? raw : "zh";
  const dict = getDictionary(lang);
  return buildPageMetadata(
    lang,
    "changelog",
    dict.nav.changelog,
    dict.changelogPage.subtitle,
  );
}

export default async function ChangelogPage({
  params,
}: {
  params: Promise<{ lang: string }>;
}) {
  const { lang: raw } = await params;
  if (!isLang(raw)) notFound();

  const lang = raw;
  const dict = getDictionary(lang);
  const items = releases[lang];

  return (
    <>
      <SiteHeader lang={lang} dict={dict} />
      <main className="subpage" id="main">
        <div className="shell">
          <a className="back-link" href={localizedPath(lang)}>
            <ArrowLeft size={15} />
            {dict.changelogPage.back}
          </a>
          <header className="subpage-head reveal">
            <p className="eyebrow">{dict.changelogPage.eyebrow}</p>
            <h1>{dict.changelogPage.title}</h1>
            <p className="section-sub">{dict.changelogPage.subtitle}</p>
          </header>

          <div className="timeline">
            {items.map((release) => (
              <article className="release reveal" key={release.version}>
                <div className="release-meta">
                  <span className="release-version">{release.version}</span>
                  <span className="release-date">{release.date}</span>
                </div>
                <div className="release-content">
                  <h2>{release.title}</h2>
                  <p>{release.body}</p>
                  <ul>
                    {release.bullets.map((bullet) => (
                      <li key={bullet}>{bullet}</li>
                    ))}
                  </ul>
                  <div className="release-links">
                    <a href={release.href} target="_blank" rel="noreferrer">
                      Release
                      <ArrowUpRight size={14} />
                    </a>
                    {release.compare ? (
                      <a
                        href={release.compare}
                        target="_blank"
                        rel="noreferrer"
                      >
                        Compare
                        <ArrowUpRight size={14} />
                      </a>
                    ) : null}
                  </div>
                </div>
              </article>
            ))}
          </div>
        </div>
      </main>
      <SiteFooter lang={lang} dict={dict} />
    </>
  );
}
