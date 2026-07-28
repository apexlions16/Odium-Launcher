import {
  CheckCircleIcon,
  ClockCountdownIcon,
  DownloadSimpleIcon,
  MagnifyingGlassIcon,
  WrenchIcon,
} from "@phosphor-icons/react";

import { cn } from "../../lib/cn";
import type { ProjectStatus } from "../../types/project";

const iconByStatus = {
  ready: DownloadSimpleIcon,
  installed: CheckCircleIcon,
  update: WrenchIcon,
  "in-development": ClockCountdownIcon,
  "not-found": MagnifyingGlassIcon,
} satisfies Record<ProjectStatus, typeof CheckCircleIcon>;

export function StatusBadge({
  label,
  status,
}: {
  label: string;
  status: ProjectStatus;
}) {
  const Icon = iconByStatus[status];

  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium",
        status === "installed" &&
          "border-success/25 bg-success/10 text-success",
        status === "update" &&
          "border-warning/25 bg-warning/10 text-warning",
        status === "in-development" &&
          "border-border-strong bg-surface-control text-text-secondary",
        status === "not-found" && "border-error/25 bg-error/10 text-error",
        status === "ready" &&
          "border-border-strong bg-surface-control text-text-primary",
      )}
    >
      <Icon aria-hidden size={14} weight="bold" />
      {label}
    </span>
  );
}
