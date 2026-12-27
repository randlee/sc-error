# @synaptic-canvas/sc-error

TypeScript support for the `sc-error/1` document schema. The package exports
the generated `ScError` type and an `isScError` type guard. It has no runtime
dependencies.

```ts
import { isScError, type ScError } from "@synaptic-canvas/sc-error";

function describe(value: unknown): string {
  if (!isScError(value)) return "Not an sc-error document";
  const error: ScError = value;
  return `${error.code}: ${error.message}`;
}
```

The type is generated from `crates/sc-error/schema/error-1.json`; generation and packing copy that canonical schema into the package. Run `npm ci` and `npm test`
to verify the generated type, build the package, and compare the guard with
the schema validator on the test corpus. Regenerate with `npm run gen` after a
schema change; do not edit `src/generated.ts` by hand. The package-level
requirements are in `docs/requirements.md`.
