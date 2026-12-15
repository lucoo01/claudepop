import type { Metadata } from "next";
import { ArrowLeft } from "lucide-react";
import { notFound } from "next/navigation";
import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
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
    "privacy",
    dict.nav.privacy,
    dict.privacyPage.subtitle,
  );
}

export default async function PrivacyPage({
  params,
}: {
  params: Promise<{ lang: string }>;
}) {
  const { lang: raw } = await params;
  if (!isLang(raw)) notFound();

  const lang = raw;
  const dict = getDictionary(lang);

  return (
    <>
      <SiteHeader lang={lang} dict={dict} />
      <main className="subpage" id="main">
        <div className="shell privacy-shell">
          <a className="back-link" href={localizedPath(lang)}>
            <ArrowLeft size={15} />
            {dict.privacyPage.back}
          </a>
          <header className="subpage-head reveal">
            <p className="eyebrow">{dict.privacyPage.eyebrow}</p>
            <h1>{dict.privacyPage.title}</h1>
            <p className="section-sub">{dict.privacyPage.subtitle}</p>
          </header>

          <div className="privacy-list">
            {dict.privacyPage.sections.map((section, index) => (
              <section className="privacy-item reveal" key={section.title}>
                <span className="privacy-index">
                  {String(index + 1).padStart(2, "0")}
                </span>
                <div>
                  <h2>{section.title}</h2>
                  <p>{section.body}</p>
                </div>
              </section>
            ))}
          </div>
        </div>
      </main>
      <SiteFooter lang={lang} dict={dict} />
    </>
  );
}
