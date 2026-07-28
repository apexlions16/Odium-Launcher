import { describe, expect, it } from "vitest";

import {
  defaultPreferences,
  parsePreferencesPayload,
  selectPreferences,
} from "./native-data";

describe("parsePreferencesPayload", () => {
  it("accepts the complete Rust preference contract", () => {
    expect(parsePreferencesPayload(defaultPreferences)).toEqual(
      defaultPreferences,
    );
  });

  it("rejects values outside the Rust persistence boundary", () => {
    expect(() =>
      parsePreferencesPayload({
        ...defaultPreferences,
        concurrentDownloads: 0,
      }),
    ).toThrow();
  });

  it("projects store metadata through the same preference schema", () => {
    expect(
      selectPreferences({
        ...defaultPreferences,
        hydrated: true,
        persistenceError: null,
      }),
    ).toEqual(defaultPreferences);
  });
});
