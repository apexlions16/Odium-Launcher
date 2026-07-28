import {
  ArchiveIcon,
  CaretRightIcon,
  DiscordLogoIcon,
  FileMagnifyingGlassIcon,
  FolderOpenIcon,
  GameControllerIcon,
  MagnifyingGlassIcon,
  ShieldCheckIcon,
  WrenchIcon,
} from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";

import { ActionButton } from "../components/ui/ActionButton";
import { PageHeader } from "../components/ui/PageHeader";
import { openTrustedExternalUrl } from "../lib/external-links";

const topics = [
  { title: "Oyun bulunamadı", icon: GameControllerIcon },
  { title: "Kurulum tamamlanmıyor", icon: WrenchIcon },
  { title: "Dosya doğrulama", icon: ShieldCheckIcon },
  { title: "Dublaj çalışmıyor", icon: FileMagnifyingGlassIcon },
  { title: "Modu güvenli kaldırma", icon: ArchiveIcon },
  { title: "Oyun güncellemesinden sonra", icon: FolderOpenIcon },
] as const;

export function SupportPage() {
  const { t } = useTranslation();

  return (
    <div className="mx-auto w-full max-w-[1350px] p-6 lg:p-8">
      <PageHeader
        description={t("support.description")}
        title={t("support.title")}
      />
      <label className="relative mt-6 block">
        <span className="sr-only">{t("support.searchPlaceholder")}</span>
        <MagnifyingGlassIcon
          aria-hidden
          className="absolute top-1/2 left-4 -translate-y-1/2 text-text-secondary"
          size={20}
        />
        <input
          className="h-14 w-full rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary pr-4 pl-12 text-sm placeholder:text-text-secondary"
          placeholder={t("support.searchPlaceholder")}
          type="search"
        />
      </label>

      <section className="mt-7" aria-labelledby="faq-title">
        <h2 className="font-display text-xl font-semibold" id="faq-title">
          {t("support.faq")}
        </h2>
        <div className="mt-4 grid gap-3 md:grid-cols-2 xl:grid-cols-3">
          {topics.map(({ title, icon: Icon }) => (
            <button
              className="group flex items-center gap-3 rounded-[var(--radius-md)] border border-border-subtle bg-surface-primary p-4 text-left transition hover:bg-surface-hover"
              key={title}
              type="button"
            >
              <Icon aria-hidden className="text-text-secondary" size={20} />
              <span className="flex-1 text-sm font-medium">{title}</span>
              <CaretRightIcon
                aria-hidden
                className="text-text-secondary transition group-hover:translate-x-0.5"
                size={16}
              />
            </button>
          ))}
        </div>
      </section>

      <div className="mt-6 grid gap-4 lg:grid-cols-2">
        <section className="rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-6">
          <ArchiveIcon aria-hidden className="text-text-secondary" size={24} />
          <h2 className="mt-5 font-display text-xl font-semibold">
            {t("support.logs")}
          </h2>
          <p className="mt-2 max-w-lg text-sm leading-6 text-text-secondary">
            {t("support.logsDescription")}
          </p>
          <ActionButton className="mt-5" disabled variant="secondary">
            {t("support.export")}
          </ActionButton>
        </section>
        <section className="rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-6">
          <DiscordLogoIcon
            aria-hidden
            className="text-text-secondary"
            size={24}
          />
          <h2 className="mt-5 font-display text-xl font-semibold">
            {t("support.discord")}
          </h2>
          <p className="mt-2 max-w-lg text-sm leading-6 text-text-secondary">
            Topluluk desteği ve proje özelindeki bilinen sorunlar için Odium
            Discord sunucusuna katıl.
          </p>
          <ActionButton
            className="mt-5"
            onClick={() =>
              void openTrustedExternalUrl("https://discord.gg/odium")
            }
          >
            {t("community.discord")}
          </ActionButton>
        </section>
      </div>
    </div>
  );
}

