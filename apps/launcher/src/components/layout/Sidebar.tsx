import {
  CaretLeftIcon,
  CaretRightIcon,
  CompassIcon,
  DownloadSimpleIcon,
  GearSixIcon,
  HouseIcon,
  LifebuoyIcon,
  NewspaperIcon,
  PulseIcon,
  SquaresFourIcon,
  UsersThreeIcon,
} from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";
import { NavLink } from "react-router";

import { cn } from "../../lib/cn";
import { usePreferencesStore } from "../../store/preferences";

const navItems = [
  { to: "/", key: "home", icon: HouseIcon, end: true },
  { to: "/library", key: "library", icon: SquaresFourIcon, end: false },
  { to: "/explore", key: "explore", icon: CompassIcon, end: false },
  { to: "/downloads", key: "downloads", icon: DownloadSimpleIcon, end: false },
  { to: "/news", key: "news", icon: NewspaperIcon, end: false },
  { to: "/community", key: "community", icon: UsersThreeIcon, end: false },
  { to: "/support", key: "support", icon: LifebuoyIcon, end: false },
  { to: "/settings", key: "settings", icon: GearSixIcon, end: false },
] as const;

export function Sidebar() {
  const { t } = useTranslation();
  const collapsed = usePreferencesStore((state) => state.sidebarCollapsed);
  const setCollapsed = usePreferencesStore(
    (state) => state.setSidebarCollapsed,
  );

  return (
    <aside
      className={cn(
        "relative z-40 flex shrink-0 flex-col border-r border-border-subtle bg-background-secondary transition-[width] duration-200 ease-[var(--ease-standard)] max-[1180px]:w-[var(--sidebar-compact-width)]",
        collapsed ? "w-[var(--sidebar-compact-width)]" : "w-[var(--sidebar-width)]",
      )}
    >
      <nav aria-label={t("common.mainNavigation")} className="flex-1 space-y-1 p-3">
        {navItems.map(({ to, key, icon: Icon, end }) => (
          <NavLink
            aria-label={t(`nav.${key}`)}
            className={({ isActive }) =>
              cn(
                "group flex h-11 items-center gap-3 rounded-[var(--radius-md)] px-3 text-sm font-medium transition",
                isActive
                  ? "bg-surface-selected text-text-primary"
                  : "text-text-secondary hover:bg-surface-hover hover:text-text-primary",
                (collapsed ? "justify-center px-0" : "") +
                  " max-[1180px]:justify-center max-[1180px]:px-0",
              )
            }
            end={end}
            key={key}
            to={to}
          >
            <Icon aria-hidden className="shrink-0" size={20} />
            <span
              className={cn(
                "truncate max-[1180px]:hidden",
                collapsed && "hidden",
              )}
            >
              {t(`nav.${key}`)}
            </span>
          </NavLink>
        ))}
      </nav>

      <div className="border-t border-border-subtle p-3">
        <div
          className={cn(
            "mb-2 rounded-[var(--radius-md)] bg-surface-faint p-3 max-[1180px]:hidden",
            collapsed && "hidden",
          )}
        >
          <div className="flex items-center justify-between text-xs">
            <span className="inline-flex items-center gap-2 text-success">
              <PulseIcon aria-hidden size={14} weight="bold" />
              {t("common.online")}
            </span>
            <span className="font-mono text-[10px] text-text-secondary">
              {t("common.version")}
            </span>
          </div>
          <div className="mt-3 flex items-center gap-2.5">
            <div className="grid size-8 place-items-center rounded-full border border-border-strong bg-surface-hover font-display text-xs font-semibold">
              O
            </div>
            <div className="min-w-0">
              <p className="truncate text-xs font-medium">{t("common.guest")}</p>
              <p className="mt-0.5 truncate text-[10px] text-text-secondary">
                {t("common.accountNotRequired")}
              </p>
            </div>
          </div>
        </div>

        <button
          aria-label={collapsed ? t("nav.expand") : t("nav.collapse")}
            className="flex h-9 w-full items-center justify-center gap-2 rounded-[var(--radius-sm)] text-xs text-text-secondary transition hover:bg-surface-control hover:text-text-primary max-[1180px]:hidden"
          onClick={() => setCollapsed(!collapsed)}
          type="button"
        >
          {collapsed ? (
            <CaretRightIcon aria-hidden size={16} />
          ) : (
            <>
              <CaretLeftIcon aria-hidden size={16} />
              <span>{t("nav.collapse")}</span>
            </>
          )}
        </button>
      </div>
    </aside>
  );
}
