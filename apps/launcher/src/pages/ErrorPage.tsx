import { WarningCircleIcon } from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";

export function ErrorPage() {
  const { t } = useTranslation();

  return (
    <div className="grid min-h-[100dvh] place-items-center bg-background-primary p-8 text-center">
      <div>
        <WarningCircleIcon
          aria-hidden
          className="mx-auto text-error"
          size={34}
        />
        <h1 className="mt-5 font-display text-3xl font-semibold">
          {t("errors.title")}
        </h1>
        <p className="mt-2 text-sm text-text-secondary">
          {t("errors.description")}
        </p>
        <Link
          className="mt-6 inline-flex h-10 items-center rounded-[var(--radius-md)] bg-text-primary px-4 text-sm font-semibold text-background-primary"
          to="/"
        >
          {t("errors.home")}
        </Link>
      </div>
    </div>
  );
}
