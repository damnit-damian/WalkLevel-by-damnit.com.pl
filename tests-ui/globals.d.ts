// Set by the app's mock core (src/dev/overflow-check.ts), called from page.evaluate in the view test.
interface Window {
  overflowing(root?: Element, limit?: number): string[];
}
