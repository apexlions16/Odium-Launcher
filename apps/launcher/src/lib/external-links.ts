import { isTauri } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

const trustedHosts = new Set([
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
    return url.protocol === "https:" && trustedHosts.has(url.hostname);
  } catch {
    return false;
  }
}

export async function openTrustedExternalUrl(candidate: string) {
  if (!isTrustedExternalUrl(candidate)) {
    throw new Error("Bu bağlantı Odium güvenilir alan adı listesinde değil.");
  }

  if (isTauri()) {
    await openUrl(candidate);
    return;
  }

  window.open(candidate, "_blank", "noopener,noreferrer");
}

