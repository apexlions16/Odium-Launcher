import { invoke, isTauri } from "@tauri-apps/api/core";

// Browser-only preview guard. The packaged app never treats this list as a
// security boundary; Rust's odium-security policy is authoritative.
const browserPreviewTrustedHosts = new Set([
  "odiumtr.com",
  "www.odiumtr.com",
  "discord.gg",
  "www.youtube.com",
  "www.instagram.com",
  "x.com",
  "store.steampowered.com",
]);

export function isTrustedExternalUrl(candidate: string) {
  try {
    const url = new URL(candidate);
    return (
      url.protocol === "https:" &&
      browserPreviewTrustedHosts.has(url.hostname)
    );
  } catch {
    return false;
  }
}

export async function openTrustedExternalUrl(candidate: string) {
  if (isTauri()) {
    await invoke("open_trusted_external_url", { url: candidate });
    return;
  }

  if (!isTrustedExternalUrl(candidate)) {
    throw new Error("Bu bağlantı Odium güvenilir alan adı listesinde değil.");
  }

  window.open(candidate, "_blank", "noopener,noreferrer");
}
