import {
  ListBulletsIcon,
  MagnifyingGlassIcon,
  SquaresFourIcon,
  SpinnerGapIcon,
} from "@phosphor-icons/react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import { ProjectCard } from "../components/project/ProjectCard";
import { ActionButton } from "../components/ui/ActionButton";
import { PageHeader } from "../components/ui/PageHeader";
import { projects } from "../data/projects";
import { cn } from "../lib/cn";

type Filter = "all" | "installed" | "update" | "not-found";

export function LibraryPage() {
  const { t } = useTranslation();
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");
  const [listView, setListView] = useState(false);
  const [scanning, setScanning] = useState(false);

  const filteredProjects = useMemo(
    () =>
      projects.filter((project) => {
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
    [filter, query],
  );

  function simulateScan() {
    setScanning(true);
    window.setTimeout(() => setScanning(false), 900);
  }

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
          <ActionButton onClick={simulateScan} variant="secondary">
            <SpinnerGapIcon
              aria-hidden
              className={scanning ? "animate-spin" : ""}
              size={18}
            />
            {t("library.scan")}
          </ActionButton>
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
        <span>{t("library.detected")}</span>
        <span aria-hidden>·</span>
        <span>{scanning ? t("library.scanning") : t("library.lastScan")}</span>
      </div>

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
    </div>
  );
}
