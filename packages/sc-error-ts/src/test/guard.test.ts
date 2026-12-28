// The expected corpus tests the shipped guard; it is not an agreement certificate.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { isScError, type ScError } from "../index.js";

const cases: {name: string; valid: boolean; value: unknown}[] = JSON.parse(
  readFileSync(new URL("../../../../crates/sc-error-http/tests/validation_cases.json", import.meta.url), "utf8"),
);
test("the public guard narrows an unknown document to ScError", () => {
  const value = cases.find(entry => entry.name === "minimal")?.value;
  assert.ok(isScError(value));
  const error: ScError = value;
  assert.equal(error.code, "STO.CONFLICT");
  assert.equal(error.message, "m");
});

for (const entry of cases) {
  test(entry.name, () => assert.equal(isScError(entry.value), entry.valid));
}
test("a cyclic cause is not a JSON document", () => {
  const value = { schema: "sc-error/1", code: "A", class: "X", severity: "error", message: "m", details: {}, hints: [], cause: [] as unknown[] };
  value.cause.push(value);
  assert.equal(isScError(value), false);
});
test("unexpected validator errors propagate", () => {
  const failure = new TypeError("inaccessible property");
  const value = new Proxy({}, { get() { throw failure; } });
  assert.throws(() => isScError(value), (error) => error === failure);
});
