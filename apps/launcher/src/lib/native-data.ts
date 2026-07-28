import { invoke, isTauri } from "@tauri-apps/api/core";
import { z } from "zod";

const preferencesObject = z.object({
  sidebarCollapsed: z.boolean(),
  reducedMotion: z.boolean(),
  compactMode: z.boolean(),
  backgroundEffects: z.boolean(),
  autoScanGames: z.boolean(),
  autoResumeDownloads: z.boolean(),
  launchAtStartup: z.boolean(),
  betaChannel: z.boolean(),
  anonymousCrashReports: z.boolean(),
  closeBehavior: z.enum(["quit", "tray", "tray-while-downloading"]),
  downloadLimitMbps: z.number().int().min(0).max(10_000),
  concurrentDownloads: z.number().int().min(1).max(4),
});
const preferencesSchema = preferencesObject.strict();

const notificationSchema = z
  .object({
    id: z.number().int().positive(),
    topic: z.enum([
      "recovery",
      "new-project",
      "new-version",
      "mod-update",
      "launcher-update",
      "news",
      "download-completed",
      "operation-failed",
    ]),
    kind: z.enum(["info", "success", "warning", "error"]),
    titleKey: z.string().min(1),
    bodyKey: z.string().min(1),
    variables: z.record(
      z.string(),
      z.union([z.string(), z.number(), z.boolean()]),
    ),
    actionRoute: z.string().startsWith("/").nullable(),
    createdAt: z.number().int(),
  })
  .strict();

export type CloseBehavior = Preferences["closeBehavior"];
export type Preferences = z.infer<typeof preferencesSchema>;
export type NotificationKind = AppNotification["kind"];
export type AppNotification = z.infer<typeof notificationSchema>;

export const defaultPreferences: Preferences = {
  sidebarCollapsed: false,
  reducedMotion: false,
  compactMode: false,
  backgroundEffects: true,
  autoScanGames: true,
  autoResumeDownloads: true,
  launchAtStartup: false,
  betaChannel: false,
  anonymousCrashReports: false,
  closeBehavior: "tray-while-downloading",
  downloadLimitMbps: 0,
  concurrentDownloads: 2,
};

export function parsePreferencesPayload(value: unknown): Preferences {
  return preferencesSchema.parse(value);
}

export function selectPreferences(value: unknown): Preferences {
  return preferencesObject.parse(value);
}

export async function getPreferences(): Promise<Preferences> {
  if (!isTauri()) {
    return defaultPreferences;
  }
  return parsePreferencesPayload(await invoke<unknown>("get_preferences"));
}

export async function savePreferences(preferences: Preferences): Promise<void> {
  if (!isTauri()) {
    return;
  }
  await invoke("save_preferences", { preferences });
}

export async function getUnreadNotifications(): Promise<AppNotification[]> {
  if (!isTauri()) {
    return [];
  }
  return z
    .array(notificationSchema)
    .parse(await invoke<unknown>("get_unread_notifications"));
}

export async function markNotificationRead(
  notificationId: number,
): Promise<void> {
  if (!isTauri()) {
    return;
  }
  await invoke("mark_notification_read", { notificationId });
}

export async function archiveNotification(
  notificationId: number,
): Promise<void> {
  if (!isTauri()) {
    return;
  }
  await invoke("archive_notification", { notificationId });
}
