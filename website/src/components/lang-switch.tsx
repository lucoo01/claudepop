"use client";

import { usePathname } from "next/navigation";

export function LangSwitch({
  lang,
  label,
}: {
  lang: "zh" | "en";
  label: string;
}) {
  const pathname = usePathname() || `/${lang}/`;
  const target = pathname.replace(
    /^\/(zh|en)(?=\/|$)/,
    lang === "zh" ? "/en" : "/zh",
  );
  const zhHref = lang === "zh" ? pathname : target;
  const enHref = lang === "en" ? pathname : target;

  return (
    <nav className="lang-switch" aria-label={label}>
      <a
        href={zhHref}
        className={lang === "zh" ? "is-active" : undefined}
        aria-current={lang === "zh" ? "page" : undefined}
      >
        中
      </a>
      <span aria-hidden="true">/</span>
      <a
        href={enHref}
        className={lang === "en" ? "is-active" : undefined}
        aria-current={lang === "en" ? "page" : undefined}
      >
        EN
      </a>
    </nav>
  );
}
