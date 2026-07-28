import {
  DownloadSimpleIcon,
  EyeIcon,
  GameControllerIcon,
  GearSixIcon,
  ShieldCheckIcon,
} from "@phosphor-icons/react";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { PageHeader } from "../components/ui/PageHeader";
import { cn } from "../lib/cn";
import { usePreferencesStore } from "../store/preferences";

type SettingsSection =
  | "general"
  | "downloads"
  | "games"
  | "appearance"
  | "privacy";

function ToggleRow({
  checked,
  description,
  label,
  onChange,
}: {
  checked: boolean;
  description: string;
  label: string;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="flex cursor-pointer items-start justify-between gap-6 rounded-[var(--radius-md)] px-1 py-4">
      <span>
        <span className="block text-sm font-medium">{label}</span>
        <span className="mt-1 block max-w-xl text-xs leading-5 text-text-secondary">
          {description}
        </span>
      </span>
      <span className="relative mt-1 shrink-0">
        <input
          checked={checked}
          className="peer sr-only"
          onChange={(event) => onChange(event.target.checked)}
          type="checkbox"
        />
        <span className="block h-6 w-11 rounded-full border border-border-strong bg-surface-control transition peer-checked:bg-text-primary" />
        <span className="absolute top-1 left-1 size-4 rounded-full bg-text-secondary transition peer-checked:translate-x-5 peer-checked:bg-background-primary" />
      </span>
    </label>
  );
}

export function SettingsPage() {
  const { t } = useTranslation();
  const [section, setSection] = useState<SettingsSection>("general");
  const preferences = usePreferencesStore();

  const sections = [
    { id: "general", icon: GearSixIcon, label: t("settings.general") },
    {
      id: "downloads",
      icon: DownloadSimpleIcon,
      label: t("settings.downloads"),
    },
    { id: "games", icon: GameControllerIcon, label: t("settings.games") },
    { id: "appearance", icon: EyeIcon, label: t("settings.appearance") },
    { id: "privacy", icon: ShieldCheckIcon, label: t("settings.privacy") },
  ] as const;

  return (
    <div className="mx-auto w-full max-w-[1350px] p-6 lg:p-8">
      <PageHeader
        description={t("settings.description")}
        title={t("settings.title")}
      />
      {preferences.persistenceError ? (
        <div
          className="mt-5 rounded-[var(--radius-md)] border border-error/20 bg-error/8 px-4 py-3 text-sm text-error"
          role="status"
        >
          {t("settings.persistenceError", {
            code: preferences.persistenceError,
          })}
        </div>
      ) : null}
      <div className="mt-6 grid gap-6 lg:grid-cols-[210px_minmax(0,1fr)]">
        <nav aria-label={t("settings.categoriesAria")} className="space-y-1">
          {sections.map(({ id, icon: Icon, label }) => (
            <button
              aria-current={section === id ? "page" : undefined}
              className={cn(
                "flex h-10 w-full items-center gap-3 rounded-[var(--radius-sm)] px-3 text-left text-sm transition",
                section === id
                  ? "bg-surface-selected text-text-primary"
                  : "text-text-secondary hover:bg-surface-subtle hover:text-text-primary",
              )}
              key={id}
              onClick={() => setSection(id)}
              type="button"
            >
              <Icon aria-hidden size={18} />
              {label}
            </button>
          ))}
        </nav>

        <section className="rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5 md:p-6">
          <h2 className="font-display text-xl font-semibold">
            {t(`settings.${section}`)}
          </h2>
          <div className="mt-3 divide-y divide-border-subtle">
            {section === "general" ? (
              <>
                <ToggleRow
                  checked={preferences.launchAtStartup}
                  description={t("settings.launchAtStartupDescription")}
                  label={t("settings.launchAtStartup")}
                  onChange={(value) =>
                    preferences.setPreference("launchAtStartup", value)
                  }
                />
                <ToggleRow
                  checked={preferences.betaChannel}
                  description={t("settings.betaChannelDescription")}
                  label={t("settings.betaChannel")}
                  onChange={(value) =>
                    preferences.setPreference("betaChannel", value)
                  }
                />
                <label className="grid gap-2 py-4 text-sm">
                  <span className="font-medium">{t("settings.language")}</span>
                  <select
                    aria-describedby="language-availability"
                    className="h-10 max-w-xs rounded-[var(--radius-sm)] border border-border-subtle bg-background-secondary px-3 text-sm"
                    disabled
                    value="tr"
                  >
                    <option value="tr">{t("settings.turkish")}</option>
                  </select>
                  <span className="text-xs text-text-secondary" id="language-availability">
                    {t("settings.englishAvailability")}
                  </span>
                </label>
                <label className="grid gap-2 py-4 text-sm">
                  <span className="font-medium">{t("settings.closeBehavior")}</span>
                  <select
                    className="h-10 max-w-md rounded-[var(--radius-sm)] border border-border-subtle bg-background-secondary px-3 text-sm"
                    onChange={(event) =>
                      preferences.setPreference(
                        "closeBehavior",
                        event.target.value as typeof preferences.closeBehavior,
                      )
                    }
                    value={preferences.closeBehavior}
                  >
                    <option value="quit">{t("settings.closeQuit")}</option>
                    <option value="tray">{t("settings.closeTray")}</option>
                    <option value="tray-while-downloading">
                      {t("settings.closeDownloading")}
                    </option>
                  </select>
                </label>
              </>
            ) : null}

            {section === "downloads" ? (
              <>
                <ToggleRow
                  checked={preferences.autoResumeDownloads}
                  description={t("settings.autoResumeDescription")}
                  label={t("settings.autoResume")}
                  onChange={(value) =>
                    preferences.setPreference("autoResumeDownloads", value)
                  }
                />
                <label className="grid gap-2 py-4 text-sm">
                  <span className="font-medium">{t("settings.concurrent")}</span>
                  <select
                    className="h-10 max-w-xs rounded-[var(--radius-sm)] border border-border-subtle bg-background-secondary px-3 text-sm"
                    onChange={(event) =>
                      preferences.setPreference(
                        "concurrentDownloads",
                        Number(event.target.value),
                      )
                    }
                    value={preferences.concurrentDownloads}
                  >
                    {[1, 2, 3, 4].map((value) => (
                      <option key={value} value={value}>
                        {value}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="grid gap-2 py-4 text-sm">
                  <span className="font-medium">{t("settings.speedLimit")}</span>
                  <select
                    className="h-10 max-w-xs rounded-[var(--radius-sm)] border border-border-subtle bg-background-secondary px-3 text-sm"
                    onChange={(event) =>
                      preferences.setPreference(
                        "downloadLimitMbps",
                        Number(event.target.value),
                      )
                    }
                    value={preferences.downloadLimitMbps}
                  >
                    <option value={0}>{t("settings.unlimited")}</option>
                    <option value={10}>10 Mbps</option>
                    <option value={25}>25 Mbps</option>
                    <option value={50}>50 Mbps</option>
                  </select>
                </label>
              </>
            ) : null}

            {section === "games" ? (
              <ToggleRow
                checked={preferences.autoScanGames}
                description={t("settings.autoScanDescription")}
                label={t("settings.autoScan")}
                onChange={(value) =>
                  preferences.setPreference("autoScanGames", value)
                }
              />
            ) : null}

            {section === "appearance" ? (
              <>
                <ToggleRow
                  checked={preferences.reducedMotion}
                  description={t("settings.reducedMotionDescription")}
                  label={t("settings.reducedMotion")}
                  onChange={(value) =>
                    preferences.setPreference("reducedMotion", value)
                  }
                />
                <ToggleRow
                  checked={preferences.compactMode}
                  description={t("settings.compactModeDescription")}
                  label={t("settings.compactMode")}
                  onChange={(value) =>
                    preferences.setPreference("compactMode", value)
                  }
                />
                <ToggleRow
                  checked={preferences.backgroundEffects}
                  description={t("settings.backgroundEffectsDescription")}
                  label={t("settings.backgroundEffects")}
                  onChange={(value) =>
                    preferences.setPreference("backgroundEffects", value)
                  }
                />
              </>
            ) : null}

            {section === "privacy" ? (
              <ToggleRow
                checked={preferences.anonymousCrashReports}
                description={t("settings.crashReportsDescription")}
                label={t("settings.crashReports")}
                onChange={(value) =>
                  preferences.setPreference("anonymousCrashReports", value)
                }
              />
            ) : null}
          </div>
        </section>
      </div>
    </div>
  );
}
