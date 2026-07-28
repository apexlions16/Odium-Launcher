import {
  FolderOpenIcon,
  ListBulletsIcon,
  MagnifyingGlassIcon,
  SquaresFourIcon,
  SpinnerGapIcon,
} from "@phosphor-icons/react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { ProjectCard } from "../components/project/ProjectCard";
import { ActionButton } from "../components/ui/ActionButton";
import { PageHeader } from "../components/ui/PageHeader";
import { projects } from "../data/projects";
import { cn } from "../lib/cn";
import {
  addManualGame,
  getDetectableGames,
  getDetectedGames,
  scanGames,
  type DetectedGame,
} from "../lib/native-data";
import { usePreferencesStore } from "../store/preferences";
import type { Project } from "../types/project";

type Filter = "all" | "installed" | "update" | "not-found";

const storeLabels: Record<DetectedGame["store"], Project["store"]> = {
  steam: "Steam",
  epic: "Epic Games",
  gog: "GOG",
  manual: "Manual",
};

export function LibraryPage() {
  const { t } = useTranslation();
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");
  const [listView, setListView] = useState(false);
  const [manualPickerOpen, setManualPickerOpen] = useState(false);
  const autoScanStarted = useRef(false);
  const autoScanGames = usePreferencesStore((state) => state.autoScanGames);
  const preferencesHydrated = usePreferencesStore((state) => state.hydrated);
  const queryClient = useQueryClient();
  const detectedQuery = useQuery({
    queryKey: ["games", "detected"],
    queryFn: getDetectedGames,
  });
  const detectableQuery = useQuery({
    queryKey: ["games", "detectable"],
    queryFn: getDetectableGames,
  });
  const scan = useMutation({
    mutationFn: scanGames,
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: ["games", "detected"] }),
  });
  const addManual = useMutation({
    mutationFn: addManualGame,
    onSuccess: (detected) => {
      if (detected) {
        setManualPickerOpen(false);
        void queryClient.invalidateQueries({
          queryKey: ["games", "detected"],
        });
      }
    },
  });
  useEffect(() => {
    if (preferencesHydrated && autoScanGames && !autoScanStarted.current) {
      autoScanStarted.current = true;
      scan.mutate();
    }
  }, [autoScanGames, preferencesHydrated, scan]);
  const detectedByProject = useMemo(
    () =>
      new Map(
        (detectedQuery.data ?? []).map((installation) => [
          installation.projectId,
          installation,
        ]),
      ),
    [detectedQuery.data],
  );
  const detectableProjectIds = useMemo(
    () =>
      new Set(
        (detectableQuery.data ?? []).map((game) => game.projectId),
      ),
    [detectableQuery.data],
  );
  const libraryProjects = useMemo(
    () =>
      projects.map((project) => {
        if (!detectableProjectIds.has(project.id)) {
          return project;
        }
        const installation = detectedByProject.get(project.id);
        if (!installation) {
          return {
            ...project,
            status: "not-found" as const,
            statusLabel: t("library.gameNotFound"),
          };
        }
        return {
          ...project,
          status: "ready" as const,
          statusLabel: t("library.verifiedInstallation"),
          store: storeLabels[installation.store],
          storeLabel:
            installation.store === "manual"
              ? t("library.manualStore")
              : undefined,
          supportedBuild:
            installation.buildId ?? installation.signatureId,
        };
      }),
    [detectableProjectIds, detectedByProject, t],
  );

  const filteredProjects = useMemo(
    () =>
      libraryProjects.filter((project) => {
        const matchesFilter =
          filter === "all" ||
          (filter === "installed" && project.status === "installed") ||
          project.status === filter;
        const normalizedQuery = query.trim().toLocaleLowerCase("tr");
        const matchesQuery =
          normalizedQuery.length === 0 ||
          project.title.toLocaleLowerCase("tr").includes(normalizedQuery);
        return matchesFilter && matchesQuery;
      }),
    [filter, libraryProjects, query],
  );

  const filters = [
    { id: "all", label: t("library.filterAll") },
    { id: "installed", label: t("library.filterInstalled") },
    { id: "update", label: t("library.filterUpdates") },
    { id: "not-found", label: t("library.filterMissing") },
  ] as const;

  return (
    <div className="mx-auto w-full max-w-[1500px] p-6 lg:p-8">
      <PageHeader
        actions={
          <>
            <ActionButton
              onClick={() => setManualPickerOpen(true)}
              variant="quiet"
            >
              <FolderOpenIcon aria-hidden size={18} />
              {t("library.manualFolder")}
            </ActionButton>
            <ActionButton
              disabled={scan.isPending}
              onClick={() => scan.mutate()}
              variant="secondary"
            >
              <SpinnerGapIcon
                aria-hidden
                className={scan.isPending ? "animate-spin" : ""}
                size={18}
              />
              {t("library.scan")}
            </ActionButton>
          </>
        }
        description={t("library.description")}
        title={t("library.title")}
      />

      <div className="mt-5 flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
        <div className="flex flex-wrap gap-2" role="group" aria-label={t("library.filtersAria")}>
          {filters.map((item) => (
            <button
              aria-pressed={filter === item.id}
              className={cn(
                "h-9 rounded-[var(--radius-sm)] px-3 text-xs font-medium transition",
                filter === item.id
                  ? "bg-text-primary text-background-primary"
                  : "border border-border-subtle bg-surface-subtle text-text-secondary hover:bg-surface-control hover:text-text-primary",
              )}
              key={item.id}
              onClick={() => setFilter(item.id)}
              type="button"
            >
              {item.label}
            </button>
          ))}
        </div>

        <div className="flex gap-2">
          <label className="relative min-w-0 flex-1 xl:w-72">
            <MagnifyingGlassIcon
              aria-hidden
              className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-text-secondary"
              size={17}
            />
            <span className="sr-only">{t("library.searchPlaceholder")}</span>
            <input
              className="h-10 w-full rounded-[var(--radius-sm)] border border-border-subtle bg-surface-subtle pr-3 pl-10 text-sm placeholder:text-text-secondary/70"
              onChange={(event) => setQuery(event.target.value)}
              placeholder={t("library.searchPlaceholder")}
              type="search"
              value={query}
            />
          </label>
          <div
            aria-label={t("library.viewAria")}
            className="flex rounded-[var(--radius-sm)] border border-border-subtle bg-surface-subtle p-1"
            role="group"
          >
            <button
              aria-label={t("library.grid")}
              aria-pressed={!listView}
              className={cn(
                "grid size-8 place-items-center rounded-md text-text-secondary",
                !listView && "bg-surface-strong text-text-primary",
              )}
              onClick={() => setListView(false)}
              type="button"
            >
              <SquaresFourIcon aria-hidden size={17} />
            </button>
            <button
              aria-label={t("library.list")}
              aria-pressed={listView}
              className={cn(
                "grid size-8 place-items-center rounded-md text-text-secondary",
                listView && "bg-surface-strong text-text-primary",
              )}
              onClick={() => setListView(true)}
              type="button"
            >
              <ListBulletsIcon aria-hidden size={17} />
            </button>
          </div>
        </div>
      </div>

      <div className="mt-5 flex items-center gap-2 text-xs text-text-secondary">
        <span>
          {t("library.detectedCount", {
            count: detectedQuery.data?.length ?? 0,
          })}
        </span>
        <span aria-hidden>·</span>
        <span>
          {scan.isPending ? t("library.scanning") : t("library.lastScan")}
        </span>
      </div>

      {scan.isError || detectedQuery.isError ? (
        <div
          className="mt-4 rounded-[var(--radius-md)] border border-error/30 bg-error/8 px-4 py-3 text-sm text-error"
          role="alert"
        >
          {t("library.scanError", { code: "ODIUM-GAME-005" })}
        </div>
      ) : null}
      {scan.data && scan.data.issues.length > 0 ? (
        <div
          className="mt-4 rounded-[var(--radius-md)] border border-warning/30 bg-warning/8 px-4 py-3 text-sm text-warning"
          role="status"
        >
          {t("library.scanIssues", { count: scan.data.issues.length })}
        </div>
      ) : null}

      <div
        className={cn(
          "mt-5",
          listView
            ? "space-y-1 rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-2"
            : "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
        )}
      >
        {filteredProjects.map((project) => (
          <ProjectCard compact={listView} key={project.id} project={project} />
        ))}
      </div>

      {manualPickerOpen ? (
        <div
          aria-labelledby="manual-game-title"
          aria-modal="true"
          className="fixed inset-0 z-50 grid place-items-center bg-background-primary/80 p-4 backdrop-blur-sm"
          role="dialog"
        >
          <section className="w-full max-w-md rounded-[var(--radius-xl)] border border-border-subtle bg-background-secondary p-5 shadow-2xl">
            <h2
              className="font-display text-xl font-semibold"
              id="manual-game-title"
            >
              {t("library.manualTitle")}
            </h2>
            <p className="mt-2 text-sm leading-6 text-text-secondary">
              {t("library.manualDescription")}
            </p>
            <div className="mt-5 grid gap-2">
              {(detectableQuery.data ?? []).map((game) => (
                <button
                  className="flex items-center justify-between rounded-[var(--radius-md)] border border-border-subtle bg-surface-subtle px-4 py-3 text-left text-sm font-medium transition hover:bg-surface-control"
                  disabled={addManual.isPending}
                  key={game.projectId}
                  onClick={() => addManual.mutate(game.projectId)}
                  type="button"
                >
                  <span>{game.displayName}</span>
                  <FolderOpenIcon aria-hidden size={18} />
                </button>
              ))}
            </div>
            {addManual.isError ? (
              <p className="mt-4 text-sm text-error" role="alert">
                {t("library.manualError", { code: "ODIUM-GAME-005" })}
              </p>
            ) : null}
            <div className="mt-5 flex justify-end">
              <ActionButton
                disabled={addManual.isPending}
                onClick={() => setManualPickerOpen(false)}
                variant="quiet"
              >
                {t("common.close")}
              </ActionButton>
            </div>
          </section>
        </div>
      ) : null}
    </div>
  );
}
