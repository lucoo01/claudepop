export const SITE_URL = (
  process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000"
).replace(/\/+$/, "");

export const REPO = "https://github.com/lucoo01/claudepop";
export const RELEASES = `${REPO}/releases`;
export const LATEST_RELEASE = `${RELEASES}/latest`;
export const ISSUES = `${REPO}/issues`;
export const LICENSE = `${REPO}/blob/master/LICENSE`;

export const INSTALL_SCRIPT =
  "https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1";

export const INSTALL_COMMAND = `iwr ${INSTALL_SCRIPT} -OutFile "$env:TEMP\\claudepop-install.ps1"; powershell -ExecutionPolicy Bypass -File "$env:TEMP\\claudepop-install.ps1"`;

export const DIRECT_DOWNLOAD = `${LATEST_RELEASE}/download/claudepop.exe`;

export const INSTALL_SCRIPT_MAC =
  "https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh";

export const INSTALL_COMMAND_MAC = `curl -fsSL ${INSTALL_SCRIPT_MAC} | bash`;

export const DIRECT_DOWNLOAD_MAC = `${LATEST_RELEASE}/download/claudepop-macos-universal.tar.gz`;

export const VERSION = "v0.5.0";

export const OG_IMAGE = "/og.png";
