import type { Metadata } from "next";
import type { Dictionary, Lang } from "@/content/types";
import { en } from "@/content/en";
import { zh } from "@/content/zh";
import { OG_IMAGE, SITE_URL } from "./site";

export const LANGS = ["zh", "en"] as const;

export function isLang(value: string): value is Lang {
  return value === "zh" || value === "en";
}

export function getDictionary(lang: Lang): Dictionary {
  return lang === "zh" ? zh : en;
}

export function localizedPath(lang: Lang, path = ""): string {
  const clean = path.replace(/^\/+|\/+$/g, "");
  return clean ? `/${lang}/${clean}/` : `/${lang}/`;
}

export function languageAlternates(path = "") {
  return {
    "zh-CN": localizedPath("zh", path),
    en: localizedPath("en", path),
    "x-default": localizedPath("zh", path),
  };
}

export function buildPageMetadata(
  lang: Lang,
  path: string,
  title: string,
  description: string,
): Metadata {
  return {
    title,
    description,
    alternates: {
      canonical: localizedPath(lang, path),
      languages: languageAlternates(path),
    },
    openGraph: {
      title,
      description,
      url: localizedPath(lang, path),
      images: [{ url: OG_IMAGE, width: 1200, height: 630, alt: title }],
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
      images: [OG_IMAGE],
    },
  };
}

export function absoluteUrl(path: string): string {
  return new URL(path, SITE_URL).toString();
}
