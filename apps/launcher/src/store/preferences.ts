import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

export type CloseBehavior = "quit" | "tray" | "tray-while-downloading";

interface PreferencesState {
  sidebarCollapsed: boolean;
  reducedMotion: boolean;
  compactMode: boolean;
  backgroundEffects: boolean;
  autoScanGames: boolean;
  autoResumeDownloads: boolean;
  launchAtStartup: boolean;
  betaChannel: boolean;
  anonymousCrashReports: boolean;
  closeBehavior: CloseBehavior;
  downloadLimitMbps: number;
  concurrentDownloads: number;
  setSidebarCollapsed: (value: boolean) => void;
  setPreference: <Key extends PreferenceValueKey>(
    key: Key,
    value: PreferencesState[Key],
  ) => void;
}

type PreferenceValueKey = {
  [Key in keyof PreferencesState]: PreferencesState[Key] extends
    | boolean
    | number
    | string
    ? Key
    : never;
}[keyof PreferencesState];

export const usePreferencesStore = create<PreferencesState>()(
  persist(
    (set) => ({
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
      setSidebarCollapsed: (sidebarCollapsed) => set({ sidebarCollapsed }),
      setPreference: (key, value) => set({ [key]: value }),
    }),
    {
      name: "odium-launcher-preferences-v1",
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        sidebarCollapsed: state.sidebarCollapsed,
        reducedMotion: state.reducedMotion,
        compactMode: state.compactMode,
        backgroundEffects: state.backgroundEffects,
        autoScanGames: state.autoScanGames,
        autoResumeDownloads: state.autoResumeDownloads,
        launchAtStartup: state.launchAtStartup,
        betaChannel: state.betaChannel,
        anonymousCrashReports: state.anonymousCrashReports,
        closeBehavior: state.closeBehavior,
        downloadLimitMbps: state.downloadLimitMbps,
        concurrentDownloads: state.concurrentDownloads,
      }),
    },
  ),
);

