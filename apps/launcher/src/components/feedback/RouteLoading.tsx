import { useTranslation } from "react-i18next";

export function RouteLoading() {
  const { t } = useTranslation();

  return (
    <div
      className="mx-auto w-full max-w-[1500px] animate-pulse space-y-6 p-6 lg:p-8"
      aria-label={t("common.loadingPage")}
      role="status"
    >
          <div className="h-9 w-64 rounded-md bg-surface-control" />
          <div className="h-4 w-96 max-w-full rounded bg-surface-subtle" />
      <div className="grid grid-cols-1 gap-4 pt-4 md:grid-cols-2 xl:grid-cols-3">
        {Array.from({ length: 6 }, (_, index) => (
          <div
              className="aspect-[16/10] rounded-[var(--radius-lg)] bg-surface-subtle"
            key={index}
          />
        ))}
      </div>
      <span className="sr-only">{t("common.loadingContent")}</span>
    </div>
  );
}
