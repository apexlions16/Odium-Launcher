import { BellIcon, CheckIcon } from "@phosphor-icons/react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";

import {
  getUnreadNotifications,
  markNotificationRead,
  type AppNotification,
} from "../../lib/native-data";
import { cn } from "../../lib/cn";

const notificationQueryKey = ["notifications", "unread"] as const;

const kindClasses: Record<AppNotification["kind"], string> = {
  info: "bg-text-secondary",
  success: "bg-success",
  warning: "bg-warning",
  error: "bg-error",
};

export function NotificationCenter() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const [open, setOpen] = useState(false);
  const query = useQuery({
    queryKey: notificationQueryKey,
    queryFn: getUnreadNotifications,
    refetchInterval: 30_000,
  });
  const acknowledge = useMutation({
    mutationFn: markNotificationRead,
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: notificationQueryKey }),
  });
  const notifications = query.data ?? [];

  const openNotification = (notification: AppNotification) => {
    acknowledge.mutate(notification.id);
    if (notification.actionRoute) {
      void navigate(notification.actionRoute);
      setOpen(false);
    }
  };

  return (
    <div className="relative">
      <button
        aria-controls="notification-center-panel"
        aria-expanded={open}
        aria-label={t("common.notifications")}
        className="relative grid size-9 place-items-center rounded-[var(--radius-sm)] text-text-secondary transition hover:bg-surface-control hover:text-text-primary"
        onClick={() => setOpen((value) => !value)}
        type="button"
      >
        <BellIcon aria-hidden size={19} />
        {notifications.length > 0 ? (
          <span
            aria-label={t("notificationCenter.unreadCount", {
              count: notifications.length,
            })}
            className="absolute top-2 right-2 size-1.5 rounded-full bg-warning"
          />
        ) : null}
      </button>

      {open ? (
        <section
          aria-label={t("common.notifications")}
          className="absolute top-11 right-0 w-80 overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-background-secondary shadow-2xl"
          id="notification-center-panel"
        >
          <div className="border-b border-border-subtle px-4 py-3">
            <h2 className="text-sm font-semibold">
              {t("common.notifications")}
            </h2>
            <p className="mt-0.5 text-xs text-text-secondary">
              {t("notificationCenter.description")}
            </p>
          </div>
          {notifications.length === 0 ? (
            <div className="px-4 py-8 text-center text-xs text-text-secondary">
              {query.isError
                ? t("notificationCenter.error")
                : t("notificationCenter.empty")}
            </div>
          ) : (
            <div className="max-h-80 overflow-y-auto p-2">
              {notifications.map((notification) => (
                <button
                  className="group flex w-full items-start gap-3 rounded-[var(--radius-md)] p-3 text-left transition hover:bg-surface-control"
                  key={notification.id}
                  onClick={() => openNotification(notification)}
                  type="button"
                >
                  <span
                    aria-hidden
                    className={cn(
                      "mt-1.5 size-2 shrink-0 rounded-full",
                      kindClasses[notification.kind],
                    )}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block text-sm font-medium">
                      {notification.title}
                    </span>
                    <span className="mt-1 line-clamp-2 block text-xs leading-5 text-text-secondary">
                      {notification.body}
                    </span>
                  </span>
                  <CheckIcon
                    aria-label={t("notificationCenter.markRead")}
                    className="mt-0.5 shrink-0 text-text-secondary opacity-0 transition group-hover:opacity-100"
                    size={15}
                  />
                </button>
              ))}
            </div>
          )}
        </section>
      ) : null}
    </div>
  );
}
