import type { Metadata } from "next";
import { GeistMono } from "geist/font/mono";
import { GeistSans } from "geist/font/sans";
import "../globals.css";
import { ScrollReveal } from "@/components/scroll-reveal";
import {
  getDictionary,
  isLang,
  languageAlternates,
  localizedPath,
} from "@/lib/i18n";
import { OG_IMAGE, SITE_URL } from "@/lib/site";

export const dynamicParams = false;

export function generateStaticParams() {
  return [{ lang: "zh" }, { lang: "en" }];
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ lang: string }>;
}): Promise<Metadata> {
  const { lang: raw } = await params;
  const lang = isLang(raw) ? raw : "zh";
  const dict = getDictionary(lang);

  return {
    metadataBase: new URL(SITE_URL),
    title: {
      default: dict.meta.title,
      template: "%s · Claudepop",
    },
    description: dict.meta.description,
    applicationName: "Claudepop",
    authors: [{ name: "lucoo01", url: "https://github.com/lucoo01" }],
    creator: "lucoo01",
    alternates: {
      canonical: localizedPath(lang),
      languages: languageAlternates(),
    },
    openGraph: {
      type: "website",
      siteName: "Claudepop",
      title: dict.meta.title,
      description: dict.meta.description,
      url: localizedPath(lang),
      images: [
        { url: OG_IMAGE, width: 1200, height: 630, alt: dict.meta.ogAlt },
      ],
    },
    twitter: {
      card: "summary_large_image",
      title: dict.meta.title,
      description: dict.meta.description,
      images: [OG_IMAGE],
    },
    icons: {
      icon: "/icon.svg",
      apple: "/apple-icon.png",
    },
  };
}

export default async function LangLayout({
  children,
  params,
}: {
  children: React.ReactNode;
  params: Promise<{ lang: string }>;
}) {
  const { lang: raw } = await params;
  const lang = isLang(raw) ? raw : "zh";

  return (
    <html
      lang={lang === "zh" ? "zh-CN" : "en"}
      className={`${GeistSans.variable} ${GeistMono.variable}`}
    >
      <body id="top">
        {children}
        <ScrollReveal />
      </body>
    </html>
  );
}
