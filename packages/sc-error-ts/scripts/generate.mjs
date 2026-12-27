import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { compileFromFile } from "json-schema-to-typescript";
import { Ajv2020 } from "ajv/dist/2020.js";
import standaloneCode from "ajv/dist/standalone/index.js";

const canonical = new URL("../../../crates/sc-error/schema/error-1.json", import.meta.url);
const schemaText = readFileSync(canonical, "utf8");
const schema = JSON.parse(schemaText);
const ajv = new Ajv2020({ strict: false, ownProperties: true, code: { source: true, esm: true } });
const validator = standaloneCode(ajv, ajv.compile(schema));
if (/\bimport\s|\brequire\s*\(/.test(validator)) {
  throw new Error("The standalone validator must contain no runtime imports");
}
mkdirSync(new URL("../schema/", import.meta.url), { recursive: true });
const outputs = [
  ["schema/error-1.json", schemaText],
  ["src/generated.ts", await compileFromFile(fileURLToPath(canonical), { bannerComment: "" })],
  ["src/generated-validator.mjs", validator + "\n"],
];
for (const [relative, text] of outputs) {
  const target = new URL("../" + relative, import.meta.url);
  if (process.argv.includes("--check")) {
    if (readFileSync(target, "utf8") !== text) throw new Error(`Stale generated file: ${relative}`);
  } else {
    writeFileSync(target, text);
  }
}
