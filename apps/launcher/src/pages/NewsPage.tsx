import { CloudArrowDownIcon } from "@phosphor-icons/react";
import { useTranslation } from "react-i18next";

import { PageHeader } from "../components/ui/PageHeader";
import { newsItems } from "../data/news";

export function NewsPage() {
  const { t } = useTranslation();

  return (
    <div className="mx-auto w-full max-w-[1350px] p-6 lg:p-8">
      <PageHeader description={t("news.description")} title={t("news.title")} />
      <div className="mt-5 inline-flex items-center gap-2 rounded-[var(--radius-sm)] border border-border-subtle bg-surface-subtle px-3 py-2 text-xs text-text-secondary">
        <CloudArrowDownIcon aria-hidden size={16} />
        {t("news.cached")}
      </div>
      <div className="mt-6 space-y-4">
        {newsItems.map((item, index) => (
          <article
            className="grid overflow-hidden rounded-[var(--radius-lg)] border border-border-subtle bg-surface-primary md:grid-cols-[240px_minmax(0,1fr)]"
            key={item.id}
          >
            <img
              alt=""
              className="h-48 w-full object-cover md:h-full"
              loading={index === 0 ? "eager" : "lazy"}
              src={item.image}
            />
            <div className="flex min-h-48 flex-col justify-center p-5 md:p-7">
              <div className="flex items-center gap-2 text-xs text-text-secondary">
                <span>{item.category}</span>
                <span aria-hidden>·</span>
                <time>{item.date}</time>
              </div>
              <h2 className="mt-3 font-display text-2xl font-semibold tracking-tight">
                {item.title}
              </h2>
              <p className="mt-3 max-w-2xl text-sm leading-6 text-text-secondary">
                {item.summary}
              </p>
            </div>
          </article>
        ))}
      </div>
    </div>
  );
}
