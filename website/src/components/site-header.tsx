import type { Dictionary, Lang } from "@/content/types";
import { localizedPath } from "@/lib/i18n";
import { REPO } from "@/lib/site";
import { GithubIcon } from "./github-icon";
import { LangSwitch } from "./lang-switch";
import { Logo } from "./logo";

export function SiteHeader({
  lang,
  dict,
}: {
  lang: Lang;
  dict: Dictionary;
}) {
  const home = localizedPath(lang);

  return (
    <header className="site-header">
      <div className="shell header-inner">
        <a className="brand" href={home} aria-label="Claudepop">
          <Logo />
          <span>Claudepop</span>
        </a>

        <nav className="nav-links" aria-label="Primary">
          <a href={`${home}#features`}>{dict.nav.features}</a>
          <a href={`${home}#how`}>{dict.nav.how}</a>
          <a href={`${home}#install`}>{dict.nav.install}</a>
          <a href={`${home}#faq`}>{dict.nav.faq}</a>
        </nav>

        <div className="header-actions">
          <a
            className="icon-link"
            href={REPO}
            target="_blank"
            rel="noreferrer"
            aria-label={dict.nav.github}
          >
            <GithubIcon size={17} />
          </a>
          <LangSwitch lang={lang} label={dict.nav.langLabel} />
          <a className="btn btn-small btn-primary" href={`${home}#install`}>
            {dict.nav.installCta}
          </a>
        </div>
      </div>
    </header>
  );
}
