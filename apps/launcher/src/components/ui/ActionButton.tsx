import type { ButtonHTMLAttributes, PropsWithChildren } from "react";

import { cn } from "../../lib/cn";

type ActionButtonProps = PropsWithChildren<
  ButtonHTMLAttributes<HTMLButtonElement> & {
    variant?: "primary" | "secondary" | "quiet" | "danger";
    size?: "sm" | "md";
  }
>;

export function ActionButton({
  children,
  className,
  variant = "primary",
  size = "md",
  type = "button",
  ...props
}: ActionButtonProps) {
  return (
    <button
      className={cn(
        "inline-flex shrink-0 items-center justify-center gap-2 rounded-[var(--radius-md)] font-medium whitespace-nowrap transition duration-150 active:translate-y-px disabled:cursor-not-allowed disabled:opacity-45",
        size === "sm" ? "h-9 px-3 text-sm" : "h-11 px-4 text-sm",
        variant === "primary" &&
          "bg-accent-primary text-background-primary hover:bg-accent-hover",
        variant === "secondary" &&
          "border border-border-subtle bg-surface-subtle text-text-primary hover:bg-surface-strong",
        variant === "quiet" &&
          "text-text-secondary hover:bg-surface-control hover:text-text-primary",
        variant === "danger" &&
          "bg-error/16 text-error hover:bg-error/22",
        className,
      )}
      type={type}
      {...props}
    >
      {children}
    </button>
  );
}
