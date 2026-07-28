import {
  CheckCircleIcon,
  DownloadSimpleIcon,
  GaugeIcon,
  QueueIcon,
} from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";

import { EmptyState } from "../components/ui/EmptyState";
import { PageHeader } from "../components/ui/PageHeader";
import { getProject } from "../data/projects";

export function DownloadsPage() {
  const { t } = useTranslation();
  const completedProject = getProject("outlast");

  return (
    <div className="mx-auto w-full max-w-[1350px] p-6 lg:p-8">
      <PageHeader
        description={t("downloads.description")}
        title={t("downloads.title")}
      />

      <div className="mt-6 grid gap-4 md:grid-cols-3">
        <div className="rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-4">
          <QueueIcon aria-hidden className="text-text-secondary" size={20} />
          <p className="mt-4 text-xs text-text-secondary">{t("downloads.queue")}</p>
          <p className="mt-1 font-display text-2xl font-semibold">
            {t("downloads.packageCount")}
          </p>
        </div>
        <div className="rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-4">
          <GaugeIcon aria-hidden className="text-text-secondary" size={20} />
          <p className="mt-4 text-xs text-text-secondary">
            {t("downloads.speedLimitLabel")}
          </p>
          <p className="mt-1 font-display text-2xl font-semibold">
            {t("downloads.unlimited")}
          </p>
        </div>
        <div className="rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-4">
          <CheckCircleIcon aria-hidden className="text-success" size={20} />
          <p className="mt-4 text-xs text-text-secondary">
            {t("downloads.verified")}
          </p>
          <p className="mt-1 font-display text-2xl font-semibold">1,6 GB</p>
        </div>
      </div>

      <div className="mt-5">
        <EmptyState
          action={
            <Link
              className="inline-flex h-10 items-center gap-2 rounded-[var(--radius-md)] bg-text-primary px-4 text-sm font-semibold text-background-primary"
              to="/explore"
            >
              <DownloadSimpleIcon aria-hidden size={17} />
              {t("nav.explore")}
            </Link>
          }
          description={t("downloads.emptyDescription")}
          icon={DownloadSimpleIcon}
          title={t("downloads.emptyTitle")}
        />
      </div>

      <section className="mt-5 rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5">
        <h2 className="font-display text-lg font-semibold">
          {t("downloads.history")}
        </h2>
        <div className="mt-4 flex items-center justify-between gap-4 rounded-[var(--radius-md)] bg-surface-faint p-3">
          <div className="flex min-w-0 items-center gap-3">
            <img
              alt=""
              className="size-11 rounded-[var(--radius-sm)] object-cover"
              src="/projects/outlast.jpg"
            />
            <div className="min-w-0">
              <p className="truncate text-sm font-medium">
                {completedProject?.title ?? t("downloads.completedProjectFallback")}
              </p>
              <p className="mt-1 text-xs text-text-secondary">
                {t("downloads.verifiedChecksum")}
              </p>
            </div>
          </div>
          <span className="inline-flex items-center gap-1.5 text-xs text-success">
            <CheckCircleIcon aria-hidden size={16} weight="fill" />
            {t("downloads.completed")}
          </span>
        </div>
      </section>
    </div>
  );
}
