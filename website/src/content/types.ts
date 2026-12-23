export type Lang = "zh" | "en";

export type Corner = "top-left" | "top-right" | "bottom-left" | "bottom-right";

export type FeatureVisual =
  | "cards"
  | "title"
  | "markdown"
  | "rules"
  | "sessions"
  | "position"
  | "history"
  | "project"
  | "update";

export interface NavCopy {
  features: string;
  how: string;
  install: string;
  faq: string;
  changelog: string;
  privacy: string;
  github: string;
  installCta: string;
  langLabel: string;
  skip: string;
}

export interface StatCopy {
  value: string;
  label: string;
}

export interface DemoCopy {
  label: string;
  info: string;
  action: string;
  cornerLabel: string;
  corners: Record<Corner, string>;
  play: string;
  pause: string;
  reset: string;
  dismiss: string;
  focus: string;
  expand: string;
  collapse: string;
  project: string;
  branch: string;
  terminalTitle: string;
  terminalLines: string[];
  infoTitle: string;
  infoBody: string;
  infoSub: string;
  markdownTitle: string;
  markdownLead: string;
  markdownBullets: string[];
  markdownResult: string;
  markdownMore: string;
  actionTitle: string;
  actionBody: string;
  actionSub: string;
  actionHint: string;
}

export interface ProblemItem {
  title: string;
  body: string;
}

export interface CompareRow {
  label: string;
  system: string;
  claudepop: string;
}

export interface FeatureItem {
  kicker: string;
  title: string;
  body: string;
  visual: FeatureVisual;
}

export interface HowStep {
  n: string;
  label: string;
  title: string;
  body: string;
}

export interface SettingRow {
  label: string;
  hint: string;
  on: boolean;
}

export interface SettingGroup {
  title: string;
  rows: SettingRow[];
}

export interface InstallStep {
  title: string;
  body: string;
}

export interface FaqItem {
  q: string;
  a: string;
}

export interface ReleaseItem {
  version: string;
  date: string;
  title: string;
  body: string;
  bullets: string[];
  href: string;
  compare?: string;
}

export interface PrivacySection {
  title: string;
  body: string;
}

export interface Dictionary {
  meta: {
    title: string;
    description: string;
    ogAlt: string;
  };
  nav: NavCopy;
  hero: {
    eyebrow: string;
    titleLines: { text: string; accent?: boolean }[];
    subtitle: string;
    primaryCta: string;
    secondaryCta: string;
    meta: string;
    platform: string;
    scroll: string;
  };
  stats: StatCopy[];
  demo: DemoCopy;
  problem: {
    eyebrow: string;
    title: string;
    subtitle: string;
    items: ProblemItem[];
  };
  comparison: {
    eyebrow: string;
    title: string;
    subtitle: string;
    system: string;
    claudepop: string;
    rows: CompareRow[];
  };
  features: {
    eyebrow: string;
    title: string;
    subtitle: string;
    items: FeatureItem[];
  };
  how: {
    eyebrow: string;
    title: string;
    subtitle: string;
    steps: HowStep[];
    footnote: string;
  };
  settings: {
    eyebrow: string;
    title: string;
    subtitle: string;
    tabs: string[];
    groups: SettingGroup[];
    note: string;
  };
  install: {
    eyebrow: string;
    title: string;
    subtitle: string;
    /** Accessible name of the Windows / macOS switch. */
    platformLabel: string;
    steps: InstallStep[];
    commandLabel: string;
    copy: string;
    copied: string;
    copyFailed: string;
    note: string;
    pin: string;
    directLabel: string;
    direct: string;
    directNote: string;
    uninstallLabel: string;
    uninstall: string[];
    allReleases: string;
  };
  /** Everything in `install` that differs on macOS; the rest is shared. */
  installMac: {
    steps: InstallStep[];
    commandLabel: string;
    directLabel: string;
    pin: string;
    direct: string;
    directNote: string;
    uninstall: string[];
  };
  faq: {
    eyebrow: string;
    title: string;
    subtitle: string;
    items: FaqItem[];
    moreTitle: string;
    moreBody: string;
    moreCta: string;
  };
  footer: {
    tagline: string;
    product: string;
    resources: string;
    other: string;
    trademark: string;
    built: string;
    backToTop: string;
  };
  changelogPage: {
    eyebrow: string;
    title: string;
    subtitle: string;
    back: string;
  };
  privacyPage: {
    eyebrow: string;
    title: string;
    subtitle: string;
    back: string;
    sections: PrivacySection[];
  };
}
