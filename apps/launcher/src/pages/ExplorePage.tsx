import { useState } from "react";
import { useTranslation } from "react-i18next";

import { ProjectCard } from "../components/project/ProjectCard";
import { PageHeader } from "../components/ui/PageHeader";
import { projects } from "../data/projects";
import { cn } from "../lib/cn";

type ExploreFilter = "all" | "official" | "fan";

export function ExplorePage() {
  const { t } = useTranslation();
  const [filter, setFilter] = useState<ExploreFilter>("all");
  const filtered = projects.filter((project) => {
    if (filter === "official") return project.official;
    if (filter === "fan") return !project.official;
    return true;
  });

  const filters = [
    ["all", t("explore.all")],
    ["official", t("explore.official")],
    ["fan", t("explore.fan")],
  ] as const;

  return (
    <div className="mx-auto w-full max-w-[1500px] p-6 lg:p-8">
      <PageHeader
        description={t("explore.description")}
        title={t("explore.title")}
      />
      <div className="mt-5 flex flex-wrap gap-2">
        {filters.map(([id, label]) => (
          <button
            aria-pressed={filter === id}
            className={cn(
              "h-9 rounded-[var(--radius-sm)] px-3 text-xs font-medium transition",
              filter === id
                ? "bg-text-primary text-background-primary"
              : "border border-border-subtle bg-surface-subtle text-text-secondary hover:bg-surface-control hover:text-text-primary",
            )}
            key={id}
            onClick={() => setFilter(id)}
            type="button"
          >
            {label}
          </button>
        ))}
      </div>
      <div className="mt-6 grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
        {filtered.map((project) => (
          <ProjectCard key={project.id} project={project} />
        ))}
      </div>
    </div>
  );
}
