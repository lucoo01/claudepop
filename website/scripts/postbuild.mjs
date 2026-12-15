import { copyFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

await copyFile(
  path.join(root, "scripts", "404.html"),
  path.join(root, "out", "404.html"),
);

console.log("Copied branded 404.html");
