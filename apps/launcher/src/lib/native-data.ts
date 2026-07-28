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

const launchTargetSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("uri"), value: z.string().min(1) }).strict(),
  z.object({ kind: z.literal("executable"), value: z.string().min(1) }).strict(),
]);

const detectedGameSchema = z
  .object({
    projectId: z.string().regex(/^[a-z0-9-]+$/),
    displayName: z.string().min(1),
    store: z.enum(["steam", "epic", "gog", "manual"]),
    storeGameId: z.string().min(1),
    installPath: z.string().min(1),
    executablePath: z.string().min(1),
    launchTarget: launchTargetSchema,
    buildId: z.string().min(1).nullable(),
    signatureId: z.string().min(1),
  })
  .strict();

const detectionIssueSchema = z
  .object({
    store: z.enum(["steam", "epic", "gog", "manual"]),
    supportCode: z.string().startsWith("ODIUM-GAME-"),
  })
  .strict();

const scanReportSchema = z
  .object({
    installations: z.array(detectedGameSchema),
    issues: z.array(detectionIssueSchema),
  })
  .strict();

const detectableGameSchema = z
  .object({
    projectId: z.string().regex(/^[a-z0-9-]+$/),
    displayName: z.string().min(1),
  })
  .strict();

export type CloseBehavior = Preferences["closeBehavior"];
export type Preferences = z.infer<typeof preferencesSchema>;
export type NotificationKind = AppNotification["kind"];
export type AppNotification = z.infer<typeof notificationSchema>;
export type DetectedGame = z.infer<typeof detectedGameSchema>;
export type GameScanReport = z.infer<typeof scanReportSchema>;
export type DetectableGame = z.infer<typeof detectableGameSchema>;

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

export function parseDetectedGames(value: unknown): DetectedGame[] {
  return z.array(detectedGameSchema).parse(value);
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

export async function getDetectableGames(): Promise<DetectableGame[]> {
  if (!isTauri()) {
    return [{ projectId: "miside", displayName: "MiSide" }];
  }
  return z
    .array(detectableGameSchema)
    .parse(await invoke<unknown>("get_detectable_games"));
}

export async function getDetectedGames(): Promise<DetectedGame[]> {
  if (!isTauri()) {
    return [];
  }
  return parseDetectedGames(await invoke<unknown>("get_detected_games"));
}

export async function scanGames(): Promise<GameScanReport> {
  if (!isTauri()) {
    return { installations: [], issues: [] };
  }
  return scanReportSchema.parse(await invoke<unknown>("scan_games"));
}

export async function addManualGame(
  projectId: string,
): Promise<DetectedGame | null> {
  if (!isTauri()) {
    return null;
  }
  return detectedGameSchema
    .nullable()
    .parse(await invoke<unknown>("add_manual_game", { projectId }));
}
