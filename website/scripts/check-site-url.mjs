const value = process.env.NEXT_PUBLIC_SITE_URL;

if (!value) {
  console.error(
    "NEXT_PUBLIC_SITE_URL is required for a production build.\n" +
      "Set it to the absolute site URL, e.g. https://claudepop-site.<account>.workers.dev",
  );
  process.exit(1);
}

let url;
try {
  url = new URL(value);
} catch {
  console.error(`NEXT_PUBLIC_SITE_URL is not a valid absolute URL: ${value}`);
  process.exit(1);
}

if (url.protocol !== "https:") {
  console.error(
    `NEXT_PUBLIC_SITE_URL must use https:// for a production build: ${value}`,
  );
  process.exit(1);
}

if (["localhost", "127.0.0.1", "::1"].includes(url.hostname)) {
  console.error(
    `NEXT_PUBLIC_SITE_URL must be a public URL, not localhost: ${value}`,
  );
  process.exit(1);
}

console.log(`NEXT_PUBLIC_SITE_URL=${url.toString().replace(/\/+$/, "")}`);
