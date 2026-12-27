import { copyFile, mkdir } from "node:fs/promises";

const source = new URL("../../../crates/sc-error/schema/error-1.json", import.meta.url);
const destination = new URL("../schema/error-1.json", import.meta.url);
await mkdir(new URL("../schema/", import.meta.url), { recursive: true });
await copyFile(source, destination);
