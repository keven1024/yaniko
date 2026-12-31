import { md5 } from "js-md5";
import { Clock, Globe, Mail, UserRound } from "lucide-react";
import prettyMilliseconds from "pretty-ms";
import type { ReactNode } from "react";
import Markdown from "react-markdown";
import { useTranslation } from "react-i18next";
import CountUp from "@/components/CountUp";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useAppBasicStat, useAppConfig } from "@/hooks/use-app";
import { renderI18n } from "@/utils/i18n";

const author = { name: "keven", email: "hi@keven.fyi", url: "https://keven.fyi", avatar: "" };

function AdministratorSkeleton() {
  return (
    <>
      <Skeleton className="size-10 shrink-0 rounded-full bg-foreground/10" />
      <div className="flex h-11 flex-1 flex-col justify-center gap-2">
        <Skeleton className="h-3 w-32 max-w-full bg-foreground/10" />
        <Skeleton className="h-4 w-24 max-w-full bg-foreground/10" />
      </div>
    </>
  );
}

function StatBadge({ title, children }: { title: string; children: ReactNode }) {
  return (
    <Tooltip>
      <TooltipTrigger
        aria-label={title}
        render={<Badge variant="outline" render={<button />} />}
        className="h-auto max-w-full gap-0.5 px-1.5 text-muted-foreground tabular-nums whitespace-normal wrap-anywhere"
      >
        {children}
      </TooltipTrigger>
      <TooltipContent>{title}</TooltipContent>
    </Tooltip>
  );
}

function formatRetention(seconds: number, locale: string) {
  const units = {
    day: Math.floor(seconds / 86400),
    hour: Math.floor(seconds / 3600) % 24,
    minute: Math.floor(seconds / 60) % 60,
    second: seconds % 60,
  };
  return Object.entries(units)
    .filter(([unit, value]) => value || (seconds === 0 && unit === "second"))
    .map(([unit, value]) => value.toLocaleString(locale, { style: "unit", unit, unitDisplay: "long" }))
    .join(" ");
}

function StatLimits({ expiration, max }: { expiration: number | null; max?: number }) {
  const { t, i18n } = useTranslation();
  const title =
    expiration === null ? t("home.about.neverExpires") : t("home.about.maxRetentionTitle", { duration: formatRetention(expiration, i18n.language) });

  return (
    <span className="flex min-w-0 flex-wrap gap-1">
      {max != null && (
        <StatBadge title={t("home.about.maxPerSessionTitle", { max: max.toLocaleString() })}>
          {max.toLocaleString()}/<UserRound />
        </StatBadge>
      )}
      <StatBadge title={title}>
        <Clock />
        {expiration === null ? "∞" : prettyMilliseconds(expiration * 1000)}
      </StatBadge>
    </span>
  );
}

function StatCard({ children, count }: { children: ReactNode; count?: number }) {
  return (
    <div className="flex flex-col justify-between rounded-lg bg-muted/60 p-3 @lg:p-4">
      <dt className="flex min-h-5 flex-wrap items-center justify-between gap-1 text-xs text-muted-foreground">{children}</dt>
      <dd className="mt-2 text-base font-semibold tracking-tight wrap-anywhere tabular-nums @lg:text-xl @5xl:text-2xl">
        {count == null ? (
          <Skeleton className="h-6 w-2/3 bg-foreground/10 @lg:h-7 @5xl:h-8" />
        ) : (
          <CountUp to={count} duration={0.6} format={(value) => Math.round(value).toLocaleString()} />
        )}
      </dd>
    </div>
  );
}

function Administrator({ about }: { about?: typeof author | null }) {
  const { t } = useTranslation();
  const admin = about && (about.name || about.email || about.url || about.avatar);
  const { avatar, name, email, url } = admin ? about : author;
  const avatarUrl = avatar?.trim() || (email?.trim() && `https://www.gravatar.com/avatar/${md5(email.trim().toLowerCase())}?s=80&d=404`);

  return (
    <>
      <Avatar size="lg">
        {avatarUrl && <AvatarImage src={avatarUrl} alt="" referrerPolicy="no-referrer" />}
        <AvatarFallback className="bg-olive-100 font-semibold text-olive-800">
          {name?.trim().charAt(0).toUpperCase() || <UserRound className="size-4" />}
        </AvatarFallback>
      </Avatar>
      <div className="min-w-0 flex-1">
        <p className="text-xs text-muted-foreground">{admin ? t("home.about.instanceAdministrator") : t("home.about.author")}</p>
        <div className="mt-1 flex flex-wrap items-center gap-x-1">
          {name && <span className="mr-1 text-base font-semibold wrap-anywhere">{name}</span>}
          {email && (
            <a className="rounded-md p-1 text-muted-foreground hover:text-foreground" href={`mailto:${email}`} title={email}>
              <Mail className="size-4" />
            </a>
          )}
          {/^https?:\/\//i.test(url) && (
            <a className="rounded-md p-1 text-muted-foreground hover:text-foreground" href={url} target="_blank" rel="noreferrer" title={url}>
              <Globe className="size-4" />
            </a>
          )}
        </div>
      </div>
    </>
  );
}

export default function InstanceAbout() {
  const { i18n, t } = useTranslation();
  const { data: config, isLoading: loadingConfig } = useAppConfig();
  const { data, error, mutate, isLoading: loadingStats } = useAppBasicStat();

  const content = config?.about?.content ?? {};
  const markdown = renderI18n([...i18n.languages, ...Object.keys(content)], content);

  return (
    <section aria-busy={loadingConfig || loadingStats} className="mt-10 space-y-4 @2xl:mt-14">
      <div className="grid gap-2 @lg:gap-3 @4xl:grid-cols-[minmax(16rem,1.5fr)_3fr]">
        <div className="flex min-w-0 items-center gap-3 rounded-lg bg-muted/60 p-3 @lg:p-4">
          {loadingConfig ? <AdministratorSkeleton /> : <Administrator about={config?.about} />}
        </div>
        {!data && error ? (
          <button className="text-sm text-muted-foreground underline" onClick={() => mutate()}>
            {t("home.about.loadError")}
          </button>
        ) : (
          <dl className="grid grid-cols-3 gap-2 @lg:gap-3">
            <StatCard count={data?.log}>
              {t("home.about.logEntries")}
              {config && <StatLimits {...config.log} />}
            </StatCard>
            <StatCard count={data?.prefix}>
              {t("home.about.prefixes")}
              {config && <StatLimits {...config.prefix} />}
            </StatCard>
            <StatCard count={data?.script}>
              {t("home.about.scripts")}
              {config && <StatLimits {...config.script} />}
            </StatCard>
          </dl>
        )}
      </div>
      {markdown && (
        <Accordion className="rounded-xl">
          <AccordionItem className="data-open:bg-transparent">
            <AccordionTrigger className="items-center px-4 py-3 text-sm focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring @2xl:px-6">
              {t("home.about.about")}
            </AccordionTrigger>
            <AccordionContent className="h-auto space-y-3 px-2 text-sm leading-6 wrap-anywhere @2xl:px-4 [&_a]:text-olive-700 [&_h1]:text-xl [&_h2]:text-lg [&_h3]:text-base [&_:is(h1,h2,h3,h4,h5,h6)]:font-semibold [&_img]:max-h-80 [&_img]:rounded-lg [&_ol]:list-decimal [&_pre]:overflow-x-auto [&_pre]:rounded-md [&_pre]:bg-muted [&_pre]:p-3 [&_ul]:list-disc [&_:is(ul,ol)]:pl-5">
              <Markdown skipHtml>{markdown}</Markdown>
            </AccordionContent>
          </AccordionItem>
        </Accordion>
      )}
    </section>
  );
}
