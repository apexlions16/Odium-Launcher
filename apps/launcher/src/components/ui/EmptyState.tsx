import type { Icon } from "@phosphor-icons/react";
import type { ReactNode } from "react";

export function EmptyState({
  icon: IconComponent,
  title,
  description,
  action,
}: {
  icon: Icon;
  title: string;
  description: string;
  action?: ReactNode;
}) {
  return (
    <section className="flex min-h-72 flex-col items-center justify-center rounded-[var(--radius-lg)] border border-dashed border-border-strong bg-surface-faint px-6 py-12 text-center">
      <span className="mb-5 grid size-12 place-items-center rounded-[var(--radius-md)] border border-border-subtle bg-surface-subtle text-text-secondary">
        <IconComponent aria-hidden size={24} />
      </span>
      <h2 className="font-display text-xl font-semibold">{title}</h2>
      <p className="mt-2 max-w-md text-sm leading-6 text-text-secondary">
        {description}
      </p>
      {action ? <div className="mt-6">{action}</div> : null}
    </section>
  );
}
