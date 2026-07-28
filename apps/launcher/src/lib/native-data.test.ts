import { describe, expect, it } from "vitest";

import { defaultPreferences, parsePreferencesPayload } from "./native-data";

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
});
