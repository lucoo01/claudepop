import { notFound } from "next/navigation";
import { Comparison } from "@/components/comparison";
import { Faq } from "@/components/faq";
import { Features } from "@/components/features";
import { Hero } from "@/components/hero";
import { HowItWorks } from "@/components/how-it-works";
import { Install } from "@/components/install";
import { JsonLd } from "@/components/json-ld";
import { Problem } from "@/components/problem";
import { SettingsShowcase } from "@/components/settings-showcase";
import { SiteFooter } from "@/components/site-footer";
import { SiteHeader } from "@/components/site-header";
import { Stats } from "@/components/stats";
import { getDictionary, isLang } from "@/lib/i18n";

export default async function HomePage({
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
      <a className="skip-link" href="#main">
        {dict.nav.skip}
      </a>
      <SiteHeader lang={lang} dict={dict} />
      <main id="main">
        <Hero dict={dict} />
        <Stats dict={dict} />
        <Problem dict={dict} />
        <Comparison dict={dict} />
        <Features dict={dict} />
        <HowItWorks dict={dict} />
        <SettingsShowcase dict={dict} />
        <Install dict={dict} />
        <Faq dict={dict} />
      </main>
      <SiteFooter lang={lang} dict={dict} />
      <JsonLd lang={lang} dict={dict} />
    </>
  );
}
