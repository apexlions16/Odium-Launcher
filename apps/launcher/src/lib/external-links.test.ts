import { describe, expect, it } from "vitest";

import { isTrustedExternalUrl } from "./external-links";

describe("isTrustedExternalUrl", () => {
  it("accepts an exact Odium HTTPS host", () => {
    expect(isTrustedExternalUrl("https://odiumtr.com/projects")).toBe(true);
  });

  it("rejects a lookalike host", () => {
    expect(isTrustedExternalUrl("https://odiumtr.com.attacker.invalid")).toBe(
      false,
    );
  });

  it("rejects non-HTTPS URLs", () => {
    expect(isTrustedExternalUrl("http://odiumtr.com")).toBe(false);
  });
});
