import {
  ArrowLeftIcon,
  ArrowRightIcon,
  BellIcon,
  DownloadSimpleIcon,
  MinusIcon,
  SquareIcon,
  XIcon,
} from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";
import { Link, useNavigate } from "react-router";

import { runWindowAction } from "../../lib/window-controls";

function WindowButton({
  label,
  children,
  danger = false,
  onClick,
}: {
  label: string;
  children: React.ReactNode;
  danger?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      aria-label={label}
      className={`grid h-full w-11 place-items-center text-text-secondary transition hover:text-text-primary ${
        danger ? "hover:bg-danger-hover" : "hover:bg-surface-control"
      }`}
      onClick={onClick}
      type="button"
    >
      {children}
    </button>
  );
}

export function TitleBar() {
  const { t } = useTranslation();
  const navigate = useNavigate();

  return (
    <header
      className="relative z-50 flex h-[var(--titlebar-height)] shrink-0 select-none items-center border-b border-border-subtle bg-background-primary/96"
      data-tauri-drag-region
    >
      <div
        className="flex h-full w-[var(--sidebar-width)] shrink-0 items-center gap-2.5 border-r border-border-subtle px-4 max-[1180px]:w-[var(--sidebar-compact-width)] max-[1180px]:justify-center max-[1180px]:px-2"
        data-tauri-drag-region
      >
        <img
          alt=""
          className="size-6 rounded-md"
          draggable={false}
          src="/brand/logo.png"
        />
        <span
          className="font-display text-sm font-semibold tracking-tight max-[1180px]:hidden"
          data-tauri-drag-region
        >
          {t("common.appName")}
        </span>
      </div>

      <div className="flex h-full min-w-0 flex-1 items-center" data-tauri-drag-region>
        <nav
          aria-label={t("common.navigationHistory")}
          className="flex h-full items-center gap-1 px-3"
        >
          <button
            aria-label={t("common.back")}
            className="grid size-8 place-items-center rounded-[var(--radius-sm)] text-text-secondary transition hover:bg-surface-control hover:text-text-primary"
            onClick={() => void navigate(-1)}
            type="button"
          >
            <ArrowLeftIcon aria-hidden size={17} />
          </button>
          <button
            aria-label={t("common.forward")}
            className="grid size-8 place-items-center rounded-[var(--radius-sm)] text-text-secondary transition hover:bg-surface-control hover:text-text-primary"
            onClick={() => void navigate(1)}
            type="button"
          >
            <ArrowRightIcon aria-hidden size={17} />
          </button>
        </nav>

        <div className="min-w-4 flex-1" data-tauri-drag-region />

        <div className="flex h-full items-center gap-1 pr-2">
          <Link
            aria-label={t("nav.downloads")}
            className="relative grid size-9 place-items-center rounded-[var(--radius-sm)] text-text-secondary transition hover:bg-surface-control hover:text-text-primary"
            to="/downloads"
          >
            <DownloadSimpleIcon aria-hidden size={19} />
          </Link>
          <button
            aria-label={t("common.notifications")}
            className="relative grid size-9 place-items-center rounded-[var(--radius-sm)] text-text-secondary transition hover:bg-surface-control hover:text-text-primary"
            type="button"
          >
            <BellIcon aria-hidden size={19} />
            <span
              aria-label={t("common.unreadNotifications")}
              className="absolute top-2 right-2 size-1.5 rounded-full bg-warning"
            />
          </button>
        </div>
      </div>

      <div className="flex h-full border-l border-border-subtle">
        <WindowButton
          label={t("common.minimize")}
          onClick={() => void runWindowAction("minimize")}
        >
          <MinusIcon aria-hidden size={15} />
        </WindowButton>
        <WindowButton
          label={t("common.maximize")}
          onClick={() => void runWindowAction("toggleMaximize")}
        >
          <SquareIcon aria-hidden size={12} />
        </WindowButton>
        <WindowButton
          danger
          label={t("common.close")}
          onClick={() => void runWindowAction("close")}
        >
          <XIcon aria-hidden size={15} />
        </WindowButton>
      </div>
    </header>
  );
}
