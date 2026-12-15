import type { Dictionary, Lang } from "@/content/types";
import { localizedPath } from "@/lib/i18n";
import { ISSUES, LICENSE, REPO, RELEASES, VERSION } from "@/lib/site";

export function SiteFooter({
  lang,
  dict,
}: {
  lang: Lang;
  dict: Dictionary;
}) {
  const home = localizedPath(lang);

  return (
    <footer className="site-footer">
      <div className="shell">
        <div className="footer-top">
          <div className="footer-brand">
            <p className="footer-wordmark">Claudepop</p>
            <p className="footer-tagline">{dict.footer.tagline}</p>
          </div>

          <div className="footer-cols">
            <div className="footer-col">
              <p className="footer-title">{dict.footer.product}</p>
              <a href={`${home}#features`}>{dict.nav.features}</a>
              <a href={`${home}#how`}>{dict.nav.how}</a>
              <a href={`${home}#install`}>{dict.nav.install}</a>
              <a href={`${home}#faq`}>{dict.nav.faq}</a>
            </div>
            <div className="footer-col">
              <p className="footer-title">{dict.footer.resources}</p>
              <a href={REPO} target="_blank" rel="noreferrer">
                GitHub
              </a>
              <a href={RELEASES} target="_blank" rel="noreferrer">
                Releases
              </a>
              <a href={ISSUES} target="_blank" rel="noreferrer">
                Issues
              </a>
              <a href={LICENSE} target="_blank" rel="noreferrer">
                MIT License
              </a>
            </div>
            <div className="footer-col">
              <p className="footer-title">{dict.footer.other}</p>
              <a href={localizedPath(lang, "changelog")}>
                {dict.nav.changelog}
              </a>
              <a href={localizedPath(lang, "privacy")}>{dict.nav.privacy}</a>
              <a href="#top">{dict.footer.backToTop}</a>
            </div>
          </div>
        </div>

        <div className="footer-bottom">
          <p>{dict.footer.trademark}</p>
          <p>
            {VERSION} · MIT · {dict.footer.built}
          </p>
        </div>
      </div>
    </footer>
  );
}
