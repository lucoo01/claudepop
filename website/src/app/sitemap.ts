import type { MetadataRoute } from "next";
import { SITE_URL } from "@/lib/site";

export const dynamic = "force-static";

const paths = ["", "changelog", "privacy"] as const;

function urlFor(lang: "zh" | "en", path: string) {
  return `${SITE_URL}/${lang}/${path}${path ? "/" : ""}`;
}

export default function sitemap(): MetadataRoute.Sitemap {
  const entries: MetadataRoute.Sitemap = [];

  for (const lang of ["zh", "en"] as const) {
    for (const path of paths) {
      entries.push({
        url: urlFor(lang, path),
        lastModified: new Date("2026-12-14"),
        changeFrequency: path ? "monthly" : "weekly",
        priority: path ? 0.6 : lang === "zh" ? 1 : 0.9,
        alternates: {
          languages: {
            "zh-CN": urlFor("zh", path),
            en: urlFor("en", path),
            "x-default": urlFor("zh", path),
          },
        },
      });
    }
  }

  return entries;
}
