import {
  ArrowSquareOutIcon,
  CheckCircleIcon,
  DownloadSimpleIcon,
  HardDriveIcon,
  PackageIcon,
  PlayIcon,
  ShieldCheckIcon,
  StorefrontIcon,
} from "@phosphor-icons/react";
import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams } from "react-router";

import { ActionButton } from "../components/ui/ActionButton";
import { StatusBadge } from "../components/ui/StatusBadge";
import { getProject } from "../data/projects";
import { cn } from "../lib/cn";
import { openTrustedExternalUrl } from "../lib/external-links";
import {
  getDetectableGames,
  getDetectedGames,
  type DetectedGame,
} from "../lib/native-data";
import type { Project } from "../types/project";

type ProjectTab = "overview" | "packages" | "credits" | "history";

export function ProjectDetailPage() {
  const { projectId } = useParams();
  const { t } = useTranslation();
  const [tab, setTab] = useState<ProjectTab>("overview");
  const catalogProject = getProject(projectId);
  const detectedQuery = useQuery({
    queryKey: ["games", "detected"],
    queryFn: getDetectedGames,
  });
  const detectableQuery = useQuery({
    queryKey: ["games", "detectable"],
    queryFn: getDetectableGames,
  });
  const installation = detectedQuery.data?.find(
    (game) => game.projectId === projectId,
  );
  const isDetectable = detectableQuery.data?.some(
    (game) => game.projectId === projectId,
  );
  const storeLabels: Record<DetectedGame["store"], Project["store"]> = {
    steam: "Steam",
    epic: "Epic Games",
    gog: "GOG",
    manual: "Manual",
  };
  const project =
    catalogProject && isDetectable
      ? installation
        ? {
            ...catalogProject,
            status: "ready" as const,
            statusLabel: t("library.verifiedInstallation"),
            store: storeLabels[installation.store],
            storeLabel:
              installation.store === "manual"
                ? t("library.manualStore")
                : undefined,
            supportedBuild:
              installation.buildId ?? installation.signatureId,
          }
        : {
            ...catalogProject,
            status: "not-found" as const,
            statusLabel: t("library.gameNotFound"),
          }
      : catalogProject;

  if (!project) {
    return (
      <div className="grid min-h-full place-items-center p-8 text-center">
        <div>
          <h1 className="font-display text-3xl font-semibold">
            {t("project.notFound")}
          </h1>
          <Link className="mt-4 inline-block text-sm text-text-secondary" to="/">
            {t("errors.home")}
          </Link>
        </div>
      </div>
    );
  }

  const tabs = [
    ["overview", t("project.overview")],
    ["packages", t("project.packages")],
    ["credits", t("project.credits")],
    ["history", t("project.history")],
  ] as const;

  return (
    <div className="min-h-full">
      <section className="relative min-h-[430px] overflow-hidden border-b border-border-subtle">
        <img
          alt=""
          className="absolute inset-0 size-full object-cover"
          src={project.image}
        />
        <div className="absolute inset-0 bg-[image:var(--detail-overlay)]" />
        <div className="relative mx-auto flex min-h-[430px] max-w-[1500px] items-end p-6 lg:p-10">
          <div className="max-w-4xl">
            <div className="flex flex-wrap items-center gap-2">
              <StatusBadge label={project.statusLabel} status={project.status} />
              <span className="rounded-full border border-border-strong bg-overlay-control px-2.5 py-1 text-xs text-text-secondary">
                {project.localizationType}
              </span>
            </div>
            <h1 className="mt-5 max-w-3xl font-display text-4xl leading-[1] font-semibold tracking-[-0.05em] text-balance md:text-6xl">
              {project.title}
            </h1>
            <p className="mt-4 max-w-2xl text-sm leading-6 text-text-on-image md:text-base">
              {project.description}
            </p>
            <div className="mt-6 flex flex-wrap gap-3">
              <ActionButton disabled>
                <DownloadSimpleIcon aria-hidden size={17} />
                {project.status === "update"
                  ? t("common.update")
                  : t("common.install")}
              </ActionButton>
              {project.trailerUrl ? (
                <ActionButton
                  onClick={() =>
                    project.trailerUrl
                      ? void openTrustedExternalUrl(project.trailerUrl)
                      : undefined
                  }
                  variant="secondary"
                >
                  <PlayIcon aria-hidden size={17} />
                  {t("project.watchTrailer")}
                </ActionButton>
              ) : null}
              {project.storeUrl ? (
                <ActionButton
                  onClick={() =>
                    project.storeUrl
                      ? void openTrustedExternalUrl(project.storeUrl)
                      : undefined
                  }
                  variant="quiet"
                >
                  <ArrowSquareOutIcon aria-hidden size={17} />
                  {t("project.storePage")}
                </ActionButton>
              ) : null}
            </div>
          </div>
        </div>
      </section>

      <div className="sticky top-0 z-20 border-b border-border-subtle bg-background-primary/94 backdrop-blur-md">
        <nav
          aria-label={t("project.tabsAria")}
          className="mx-auto flex max-w-[1500px] gap-1 overflow-x-auto px-6 lg:px-10"
        >
          {tabs.map(([id, label]) => (
            <button
              aria-selected={tab === id}
              className={cn(
                "relative h-13 shrink-0 px-3 text-sm font-medium text-text-secondary transition hover:text-text-primary",
                tab === id && "text-text-primary",
              )}
              key={id}
              onClick={() => setTab(id)}
              role="tab"
              type="button"
            >
              {label}
              {tab === id ? (
                <span className="absolute right-3 bottom-0 left-3 h-0.5 bg-text-primary" />
              ) : null}
            </button>
          ))}
        </nav>
      </div>

      <div className="mx-auto max-w-[1500px] p-6 lg:p-10">
        {tab === "overview" ? (
          <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_360px]">
            <section>
              <h2 className="font-display text-2xl font-semibold">
                {t("project.overview")}
              </h2>
              <p className="mt-4 max-w-3xl text-sm leading-7 text-text-secondary">
                {project.longDescription}
              </p>
              <div className="mt-7 aspect-[16/7] overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary">
                <img
                  alt={t("project.screenshotAlt", { title: project.shortTitle })}
                  className="size-full object-cover"
                  src={project.image}
                />
              </div>
            </section>
            <aside className="h-fit rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5">
              <dl className="space-y-4 text-sm">
                <div className="flex items-start gap-3">
                  <StorefrontIcon
                    aria-hidden
                    className="mt-0.5 text-text-secondary"
                    size={18}
                  />
                  <div>
                    <dt className="text-xs text-text-secondary">
                      {t("project.store")}
                    </dt>
                    <dd className="mt-1 font-medium">
                      {project.storeLabel ?? project.store}
                    </dd>
                  </div>
                </div>
                <div className="flex items-start gap-3">
                  <ShieldCheckIcon
                    aria-hidden
                    className="mt-0.5 text-text-secondary"
                    size={18}
                  />
                  <div>
                    <dt className="text-xs text-text-secondary">
                      {t("project.supportedBuild")}
                    </dt>
                    <dd className="mt-1 font-medium">{project.supportedBuild}</dd>
                  </div>
                </div>
                <div className="flex items-start gap-3">
                  <DownloadSimpleIcon
                    aria-hidden
                    className="mt-0.5 text-text-secondary"
                    size={18}
                  />
                  <div>
                    <dt className="text-xs text-text-secondary">
                      {t("project.downloadSize")}
                    </dt>
                    <dd className="mt-1 font-medium">{project.downloadSize}</dd>
                  </div>
                </div>
                <div className="flex items-start gap-3">
                  <HardDriveIcon
                    aria-hidden
                    className="mt-0.5 text-text-secondary"
                    size={18}
                  />
                  <div>
                    <dt className="text-xs text-text-secondary">
                      {t("project.installedSize")}
                    </dt>
                    <dd className="mt-1 font-medium">{project.installedSize}</dd>
                  </div>
                </div>
              </dl>
            </aside>
          </div>
        ) : null}

        {tab === "packages" ? (
          <section>
            <h2 className="font-display text-2xl font-semibold">
              {t("project.packages")}
            </h2>
            <article className="mt-5 rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5">
              <div className="flex flex-col gap-5 md:flex-row md:items-center md:justify-between">
                <div className="flex items-start gap-4">
                  <span className="grid size-11 place-items-center rounded-[var(--radius-md)] bg-surface-control text-text-secondary">
                    <PackageIcon aria-hidden size={22} />
                  </span>
                  <div>
                    <h3 className="font-medium">{t("project.packageTitle")}</h3>
                    <p className="mt-1 text-xs text-text-secondary">
                      {t("project.required")} · v{project.modVersion}
                    </p>
                  </div>
                </div>
                <div className="text-sm md:text-right">
                  <p>{project.downloadSize}</p>
                  <p className="mt-1 text-xs text-text-secondary">
                    {t("project.installationLabel")}: {project.installedSize}
                  </p>
                </div>
              </div>
            </article>
            <div className="mt-4 flex gap-3 rounded-[var(--radius-md)] border border-success/20 bg-success/7 p-4">
              <ShieldCheckIcon
                aria-hidden
                className="mt-0.5 shrink-0 text-success"
                size={20}
              />
              <div>
                <h3 className="text-sm font-medium">{t("project.safeInstall")}</h3>
                <p className="mt-1 text-xs leading-5 text-text-secondary">
                  {t("project.safeInstallDescription")}
                </p>
              </div>
            </div>
          </section>
        ) : null}

        {tab === "credits" ? (
          <section>
            <h2 className="font-display text-2xl font-semibold">
              {t("project.credits")}
            </h2>
            <div className="mt-5 grid gap-3 md:grid-cols-2">
              {(
                t("project.creditEntries", {
                  returnObjects: true,
                }) as { role: string; name: string }[]
              ).map(({ role, name }) => (
                <div
                  className="rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-4"
                  key={`${role}-${name}`}
                >
                  <p className="text-xs text-text-secondary">{role}</p>
                  <p className="mt-1 text-sm font-medium">{name}</p>
                </div>
              ))}
            </div>
          </section>
        ) : null}

        {tab === "history" ? (
          <section>
            <h2 className="font-display text-2xl font-semibold">
              {t("project.history")}
            </h2>
            <div className="mt-5 flex gap-4 rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-5">
              <CheckCircleIcon
                aria-hidden
                className="mt-0.5 shrink-0 text-success"
                size={20}
                weight="fill"
              />
              <div>
                <div className="flex flex-wrap items-center gap-2">
                  <h3 className="text-sm font-medium">v{project.modVersion}</h3>
                  <span className="text-xs text-text-secondary">
                    {project.updatedAt}
                  </span>
                </div>
                <p className="mt-2 text-sm leading-6 text-text-secondary">
                  {t("project.historyDescription")}
                </p>
              </div>
            </div>
          </section>
        ) : null}

        <div className="mt-8 rounded-[var(--radius-md)] border border-warning/20 bg-warning/7 p-4">
          <p className="text-sm font-medium">{t("project.phaseNotice")}</p>
          <p className="mt-1 text-xs leading-5 text-text-secondary">
            {t("project.phaseNoticeDescription")}
          </p>
        </div>
      </div>
    </div>
  );
}
