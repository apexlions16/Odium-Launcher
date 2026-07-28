import {
  ArrowRightIcon,
  CheckCircleIcon,
  DiscordLogoIcon,
  DownloadSimpleIcon,
  GlobeIcon,
  InstagramLogoIcon,
  PlayIcon,
  ShieldCheckIcon,
  YoutubeLogoIcon,
} from "@phosphor-icons/react";
import { motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";

import { ProjectCard } from "../components/project/ProjectCard";
import { StatusBadge } from "../components/ui/StatusBadge";
import { newsItems } from "../data/news";
import { projects } from "../data/projects";
import { openTrustedExternalUrl } from "../lib/external-links";

const communityLinks = [
  {
    label: "Discord",
    url: "https://discord.gg/odium",
    icon: DiscordLogoIcon,
  },
  {
    label: "YouTube",
    url: "https://www.youtube.com/@StudiOdium",
    icon: YoutubeLogoIcon,
  },
  {
    label: "Instagram",
    url: "https://www.instagram.com/odium.studio",
    icon: InstagramLogoIcon,
  },
  { label: "odiumtr.com", url: "https://odiumtr.com/", icon: GlobeIcon },
] as const;

export function HomePage() {
  const { t } = useTranslation();
  const featuredProject = projects[0];

  if (!featuredProject) {
    return null;
  }

  return (
    <div className="mx-auto w-full max-w-[1600px] p-4 sm:p-6 lg:p-8">
      <section className="relative min-h-[470px] overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary lg:min-h-[520px]">
        <img
          alt=""
          className="absolute inset-0 size-full object-cover object-center"
          fetchPriority="high"
          src={featuredProject.image}
        />
        <div className="absolute inset-0 bg-[linear-gradient(90deg,rgba(6,7,6,.98)_0%,rgba(6,7,6,.88)_38%,rgba(6,7,6,.32)_72%,rgba(6,7,6,.24)_100%)] max-md:bg-[linear-gradient(0deg,rgba(6,7,6,.98)_0%,rgba(6,7,6,.68)_70%,rgba(6,7,6,.38)_100%)]" />
        <div className="absolute inset-0 bg-[linear-gradient(0deg,rgba(6,7,6,.58),transparent_48%)]" />

        <motion.div
          animate={{ opacity: 1, x: 0 }}
          className="relative z-10 flex min-h-[470px] max-w-2xl flex-col justify-end p-6 sm:p-8 lg:min-h-[520px] lg:justify-center lg:p-12"
          initial={{ opacity: 0, x: -16 }}
          transition={{ duration: 0.42, ease: [0.16, 1, 0.3, 1] }}
        >
          <div className="mb-5 flex flex-wrap items-center gap-2">
            <StatusBadge
              label={featuredProject.statusLabel}
              status={featuredProject.status}
            />
            <span className="inline-flex items-center gap-1.5 rounded-full border border-white/12 bg-black/30 px-2.5 py-1 text-xs text-text-secondary">
              <ShieldCheckIcon aria-hidden size={14} />
              {t("home.officialProject")}
            </span>
          </div>
          <p className="font-mono text-[11px] font-medium tracking-[0.16em] text-text-secondary uppercase">
            {t("home.eyebrow")}
          </p>
          <h1 className="mt-3 max-w-xl font-display text-5xl leading-[0.96] font-semibold tracking-[-0.055em] text-balance sm:text-6xl lg:text-7xl">
            MiSide
            <span className="mt-2 block text-[0.58em] leading-none font-medium tracking-[-0.035em] text-text-secondary">
              Türkçe Dublaj
            </span>
          </h1>
          <p className="mt-6 max-w-lg text-sm leading-6 text-[#d2d3cf] sm:text-base">
            {t("home.featuredDescription")}
          </p>
          <div className="mt-7 flex flex-wrap gap-3">
            <Link
              className="inline-flex h-11 items-center gap-2 rounded-[var(--radius-md)] bg-white px-4 text-sm font-semibold text-black transition hover:bg-[#e8e8e5] active:translate-y-px"
              to={`/projects/${featuredProject.id}`}
            >
              <PlayIcon aria-hidden size={17} weight="fill" />
              {t("common.learnMore")}
            </Link>
            <button
              aria-describedby="phase-one-install-note"
              className="inline-flex h-11 cursor-not-allowed items-center gap-2 rounded-[var(--radius-md)] border border-white/14 bg-black/25 px-4 text-sm font-medium text-text-secondary"
              disabled
              type="button"
            >
              <DownloadSimpleIcon aria-hidden size={17} />
              {t("common.install")}
            </button>
          </div>
          <p className="mt-3 text-xs text-text-secondary" id="phase-one-install-note">
            {t("home.installPhaseNotice")}
          </p>
        </motion.div>

        <div className="absolute right-6 bottom-6 z-10 hidden w-64 rounded-[var(--radius-md)] border border-white/12 bg-black/55 p-4 backdrop-blur-md xl:block">
          <div className="flex items-center justify-between">
            <span className="text-xs font-medium">{t("home.systemCheck")}</span>
            <CheckCircleIcon
              aria-label={t("home.success")}
              className="text-success"
              size={18}
              weight="fill"
            />
          </div>
          <dl className="mt-4 space-y-2.5 text-xs">
            <div className="flex justify-between gap-4">
              <dt className="text-text-secondary">{t("home.game")}</dt>
              <dd>{t("home.foundOnSteam")}</dd>
            </div>
            <div className="flex justify-between gap-4">
              <dt className="text-text-secondary">{t("home.version")}</dt>
              <dd className="text-success">{t("home.fullyCompatible")}</dd>
            </div>
            <div className="flex justify-between gap-4">
              <dt className="text-text-secondary">{t("home.requiredSpace")}</dt>
              <dd>4,1 GB</dd>
            </div>
          </dl>
        </div>
      </section>

      <section className="py-9 lg:py-11" aria-labelledby="library-heading">
        <div className="mb-5 flex items-end justify-between gap-4">
          <div>
            <h2
              className="font-display text-2xl font-semibold tracking-tight"
              id="library-heading"
            >
              {t("home.libraryTitle")}
            </h2>
            <p className="mt-1 text-sm text-text-secondary">
              {t("home.libraryDescription")}
            </p>
          </div>
          <Link
            className="hidden items-center gap-2 text-sm font-medium text-text-secondary transition hover:text-text-primary sm:flex"
            to="/library"
          >
            {t("common.viewAll")}
            <ArrowRightIcon aria-hidden size={16} />
          </Link>
        </div>
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {projects.slice(0, 3).map((project) => (
            <ProjectCard key={project.id} project={project} />
          ))}
        </div>
      </section>

      <div className="grid gap-5 pb-9 lg:grid-cols-[1.05fr_.95fr] lg:pb-11">
        <section
          aria-labelledby="updates-heading"
          className="rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5"
        >
          <div className="mb-4 flex items-center justify-between">
            <h2 className="font-display text-xl font-semibold" id="updates-heading">
              {t("home.updatesTitle")}
            </h2>
            <Link
              className="text-xs font-medium text-text-secondary hover:text-text-primary"
              to="/downloads"
            >
              {t("nav.downloads")}
            </Link>
          </div>
          <div className="space-y-1">
            {projects.slice(3, 6).map((project) => (
              <ProjectCard compact key={project.id} project={project} />
            ))}
          </div>
        </section>

        <section
          aria-labelledby="news-heading"
          className="rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary p-5"
        >
          <div className="mb-4 flex items-center justify-between">
            <h2 className="font-display text-xl font-semibold" id="news-heading">
              {t("home.newsTitle")}
            </h2>
            <Link
              className="text-xs font-medium text-text-secondary hover:text-text-primary"
              to="/news"
            >
              {t("common.viewAll")}
            </Link>
          </div>
          <div className="space-y-1">
            {newsItems.map((item) => (
              <article
                className="grid grid-cols-[72px_minmax(0,1fr)] gap-3 rounded-[var(--radius-md)] p-2.5 transition hover:bg-white/4"
                key={item.id}
              >
                <img
                  alt=""
                  className="h-14 w-[72px] rounded-[var(--radius-sm)] object-cover"
                  loading="lazy"
                  src={item.image}
                />
                <div className="min-w-0">
                  <div className="flex items-center gap-2 text-[10px] text-text-secondary">
                    <span>{item.category}</span>
                    <span aria-hidden>·</span>
                    <time>{item.date}</time>
                  </div>
                  <h3 className="line-clamp-2 mt-1 text-sm font-medium leading-5">
                    {item.title}
                  </h3>
                </div>
              </article>
            ))}
          </div>
        </section>
      </div>

      <section className="mb-4 grid overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-[#111210] lg:grid-cols-[1fr_auto]">
        <div className="p-6 lg:p-8">
          <h2 className="max-w-xl font-display text-3xl font-semibold tracking-[-0.04em] text-balance">
            {t("home.communityTitle")}
          </h2>
          <p className="mt-3 max-w-xl text-sm leading-6 text-text-secondary">
            {t("home.communityDescription")}
          </p>
        </div>
        <div className="grid grid-cols-2 border-t border-border-subtle lg:w-[420px] lg:grid-cols-4 lg:border-t-0 lg:border-l">
          {communityLinks.map(({ label, url, icon: Icon }) => (
            <button
              className="flex min-h-24 flex-col items-center justify-center gap-2 border-r border-border-subtle text-xs text-text-secondary transition last:border-r-0 hover:bg-white/5 hover:text-text-primary lg:min-h-full"
              key={label}
              onClick={() => void openTrustedExternalUrl(url)}
              type="button"
            >
              <Icon aria-hidden size={20} />
              {label}
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}
