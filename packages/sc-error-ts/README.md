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

The type and standalone guard are generated from `crates/sc-error/schema/error-1.json`; generation and packing copy the canonical schema into the package. Run `npm ci` and `npm test`
to verify the generated type, build the package, and test the generated standalone guard on the contract corpus. Regenerate with `npm run gen` after a
schema change; do not edit the generated type or validator by hand. The package-level
requirements are in `docs/requirements.md`.
