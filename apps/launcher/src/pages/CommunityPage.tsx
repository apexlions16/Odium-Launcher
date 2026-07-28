import {
  DiscordLogoIcon,
  GlobeIcon,
  InstagramLogoIcon,
  MicrophoneStageIcon,
  XLogoIcon,
  YoutubeLogoIcon,
} from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";

import { ActionButton } from "../components/ui/ActionButton";
import { PageHeader } from "../components/ui/PageHeader";
import { openTrustedExternalUrl } from "../lib/external-links";

const socialLinks = [
  {
    key: "discord",
    handle: "discord.gg/odium",
    url: "https://discord.gg/odium",
    icon: DiscordLogoIcon,
  },
  {
    key: "youtube",
    handle: "@StudiOdium",
    url: "https://www.youtube.com/@StudiOdium",
    icon: YoutubeLogoIcon,
  },
  {
    key: "instagram",
    handle: "@odium.studio",
    url: "https://www.instagram.com/odium.studio",
    icon: InstagramLogoIcon,
  },
  {
    key: "x",
    handle: "@studiodium",
    url: "https://x.com/studiodium",
    icon: XLogoIcon,
  },
  {
    key: "website",
    handle: "odiumtr.com",
    url: "https://odiumtr.com/",
    icon: GlobeIcon,
  },
] as const;

export function CommunityPage() {
  const { t } = useTranslation();

  return (
    <div className="mx-auto w-full max-w-[1350px] p-6 lg:p-8">
      <PageHeader
        description={t("community.description")}
        title={t("community.title")}
      />
      <div className="mt-6 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
        {socialLinks.map(({ key, handle, url, icon: Icon }) => (
          <button
            className="group flex items-center gap-4 rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5 text-left transition hover:bg-surface-hover"
            key={key}
            onClick={() => void openTrustedExternalUrl(url)}
            type="button"
          >
            <span className="grid size-11 place-items-center rounded-[var(--radius-md)] bg-white/6 text-text-secondary transition group-hover:text-text-primary">
              <Icon aria-hidden size={23} />
            </span>
            <span>
              <span className="block text-sm font-medium">
                {t(`community.${key}`)}
              </span>
              <span className="mt-1 block text-xs text-text-secondary">
                {handle}
              </span>
            </span>
          </button>
        ))}
      </div>
      <section className="relative mt-5 overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-7 lg:p-10">
        <img
          alt=""
          className="absolute inset-y-0 right-0 hidden h-full w-1/2 object-cover opacity-30 [mask-image:linear-gradient(to_right,transparent,black)] lg:block"
          src="/projects/fnafsb.jpg"
        />
        <div className="relative max-w-2xl">
          <MicrophoneStageIcon
            aria-hidden
            className="text-text-secondary"
            size={28}
          />
          <h2 className="mt-5 font-display text-3xl font-semibold tracking-tight">
            {t("community.joinTeam")}
          </h2>
          <p className="mt-3 text-sm leading-6 text-text-secondary">
            {t("community.joinDescription")}
          </p>
          <ActionButton
            className="mt-6"
            onClick={() => void openTrustedExternalUrl("https://odiumtr.com/")}
          >
            {t("community.joinTeam")}
          </ActionButton>
        </div>
      </section>
    </div>
  );
}

