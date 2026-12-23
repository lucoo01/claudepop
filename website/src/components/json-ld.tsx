import type { Dictionary, Lang } from "@/content/types";
import { LATEST_RELEASE, REPO, SITE_URL, VERSION } from "@/lib/site";

export function JsonLd({
  lang,
  dict,
}: {
  lang: Lang;
  dict: Dictionary;
}) {
  const data = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "Claudepop",
    applicationCategory: "DeveloperApplication",
    operatingSystem: "Windows 11, macOS",
    description: dict.meta.description,
    url: `${SITE_URL}/${lang}/`,
    downloadUrl: LATEST_RELEASE,
    softwareVersion: VERSION,
    license: `${REPO}/blob/master/LICENSE`,
    offers: {
      "@type": "Offer",
      price: "0",
      priceCurrency: "USD",
    },
    author: {
      "@type": "Person",
      name: "lucoo01",
      url: "https://github.com/lucoo01",
    },
  };

  return (
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{ __html: JSON.stringify(data) }}
    />
  );
}
