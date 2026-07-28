import { describe, expect, it } from "vitest";

import {
  defaultPreferences,
  parseDetectedGames,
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

describe("parseDetectedGames", () => {
  it("accepts the typed Rust game-detection boundary", () => {
    expect(
      parseDetectedGames([
        {
          projectId: "miside",
          displayName: "MiSide",
          store: "steam",
          storeGameId: "2527500",
          installPath: "C:\\Games\\MiSide",
          executablePath: "C:\\Games\\MiSide\\MiSideFull.exe",
          launchTarget: {
            kind: "uri",
            value: "steam://rungameid/2527500",
          },
          buildId: "16021524",
          signatureId: "miside-unity-layout-v1",
        },
      ]),
    ).toHaveLength(1);
  });
});
