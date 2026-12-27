import type { ScError1ErrorDocument } from "./generated.js";
import validate from "./generated-validator.mjs";

/** An sc-error/1 document. [REQ-SET-0002] */
export type ScError = ScError1ErrorDocument;

/** Validates against the canonical schema's standalone guard. [REQ-SET-0002, D76] */
export function isScError(value: unknown): value is ScError {
  try {
    return validate(value);
  } catch (error) {
    if (error instanceof RangeError) return false;
    throw error;
  }
}
