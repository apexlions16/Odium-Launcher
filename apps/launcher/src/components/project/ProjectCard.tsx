import {
  ArrowRightIcon,
  GameControllerIcon,
  ShieldCheckIcon,
} from "@phosphor-icons/react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";

import type { Project } from "../../types/project";
import { StatusBadge } from "../ui/StatusBadge";

export function ProjectCard({
  project,
  compact = false,
}: {
  project: Project;
  compact?: boolean;
}) {
  const { t } = useTranslation();

  if (compact) {
    return (
      <Link
        className="group grid grid-cols-[56px_minmax(0,1fr)_auto] items-center gap-4 rounded-[var(--radius-md)] border border-transparent p-2.5 transition hover:border-border-subtle hover:bg-surface-subtle"
        to={`/projects/${project.id}`}
      >
        <img
          alt=""
          className="size-14 rounded-[var(--radius-sm)] object-cover"
          loading="lazy"
          src={project.image}
        />
        <span className="min-w-0">
          <span className="block truncate text-sm font-medium">
            {project.shortTitle}
          </span>
          <span className="mt-1 flex items-center gap-2 text-xs text-text-secondary">
            <span>{project.localizationType}</span>
            <span aria-hidden>·</span>
            <span>{project.storeLabel ?? project.store}</span>
          </span>
        </span>
        <StatusBadge label={project.statusLabel} status={project.status} />
      </Link>
    );
  }

  return (
    <motion.article
      className="group overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary"
      transition={{ duration: 0.18 }}
      whileHover={{ y: -3 }}
    >
      <Link
        aria-label={t("common.viewProject", { title: project.title })}
        className="block"
        to={`/projects/${project.id}`}
      >
        <div className="relative aspect-[16/9] overflow-hidden bg-background-secondary">
          <img
            alt={t("common.projectCover", { title: project.shortTitle })}
            className="size-full object-cover transition duration-500 ease-[var(--ease-standard)] group-hover:scale-[1.025]"
            loading="lazy"
            src={project.image}
          />
          <div className="absolute inset-0 bg-[image:var(--image-scrim)]" />
          <div className="absolute right-3 bottom-3 left-3 flex items-end justify-between gap-3">
            <StatusBadge label={project.statusLabel} status={project.status} />
            {project.official ? (
              <span className="rounded-full bg-accent-primary px-2.5 py-1 text-xs font-semibold text-background-primary">
                {t("common.official")}
              </span>
            ) : null}
          </div>
        </div>
        <div className="p-4">
          <div className="flex items-start justify-between gap-4">
            <div className="min-w-0">
              <h3 className="line-clamp-2 font-display text-lg font-semibold tracking-tight">
                {project.shortTitle}
              </h3>
              <p className="mt-1 text-xs text-text-secondary">
                {project.localizationType}
              </p>
            </div>
            <ArrowRightIcon
              aria-hidden
              className="mt-1 shrink-0 text-text-secondary transition group-hover:translate-x-1 group-hover:text-text-primary"
              size={18}
            />
          </div>
          <p className="line-clamp-2 mt-3 min-h-10 text-sm leading-5 text-text-secondary">
            {project.description}
          </p>
          <div className="mt-4 flex items-center gap-4 border-t border-border-subtle pt-3 text-xs text-text-secondary">
            <span className="inline-flex items-center gap-1.5">
              <GameControllerIcon aria-hidden size={15} />
              {project.storeLabel ?? project.store}
            </span>
            <span className="inline-flex items-center gap-1.5">
              <ShieldCheckIcon aria-hidden size={15} />
              <span className="truncate" title={project.supportedBuild}>
                {project.supportedBuild}
              </span>
            </span>
          </div>
        </div>
      </Link>
    </motion.article>
  );
}
