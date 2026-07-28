import { create } from "zustand";

import {
  defaultPreferences,
  getPreferences,
  savePreferences,
  type Preferences,
} from "../lib/native-data";

interface PreferencesState extends Preferences {
  hydrated: boolean;
  persistenceError: string | null;
  hydrate: () => Promise<void>;
  setSidebarCollapsed: (value: boolean) => void;
  setPreference: <Key extends PreferenceValueKey>(
    key: Key,
    value: PreferencesState[Key],
  ) => void;
}

type PreferenceValueKey = {
  [Key in keyof Preferences]: Preferences[Key] extends boolean | number | string
    ? Key
    : never;
}[keyof Preferences];

let writeQueue = Promise.resolve();

function selectPreferences(state: PreferencesState): Preferences {
  return {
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
  };
}

export const usePreferencesStore = create<PreferencesState>((set, get) => {
  const queueSave = () => {
    const snapshot = selectPreferences(get());
    writeQueue = writeQueue
      .then(() => savePreferences(snapshot))
      .then(() => set({ persistenceError: null }))
      .catch(() => set({ persistenceError: "ODIUM-DATA-012" }));
  };

  return {
    ...defaultPreferences,
    hydrated: false,
    persistenceError: null,
    hydrate: async () => {
      if (get().hydrated) {
        return;
      }
      try {
        const preferences = await getPreferences();
        set({ ...preferences, hydrated: true, persistenceError: null });
      } catch {
        set({ hydrated: true, persistenceError: "ODIUM-DATA-012" });
      }
    },
    setSidebarCollapsed: (sidebarCollapsed) => {
      set({ sidebarCollapsed });
      queueSave();
    },
    setPreference: (key, value) => {
      set({ [key]: value } as Partial<PreferencesState>);
      queueSave();
    },
  };
});
