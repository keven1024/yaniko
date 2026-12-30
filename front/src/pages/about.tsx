import { md5 } from "js-md5";
import { Globe, Mail, UserRound } from "lucide-react";
import Markdown from "react-markdown";
import { useTranslation } from "react-i18next";
import CountUp from "@/components/CountUp";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { useAppBasicStat, useAppConfig } from "@/hooks/use-app";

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

function StatCard({ label, count, max }: { label: string; count?: number; max?: number }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col justify-between rounded-lg bg-muted/60 p-3 @lg:p-4">
      <dt className="flex min-h-5 flex-wrap items-center justify-between gap-x-1 gap-y-0.5 text-xs text-muted-foreground">
        {label}
        {max != null && (
          <Badge
            variant="outline"
            title={t("home.about.maxPerSessionTitle", { max: max.toLocaleString() })}
            className="h-auto max-w-full px-1.5 text-muted-foreground tabular-nums whitespace-normal wrap-anywhere"
          >
            {t("home.about.maxPerSessionBadge", { max: max.toLocaleString() })}
          </Badge>
        )}
      </dt>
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
  const markdown = [i18n.language, ...i18n.languages, ...Object.keys(content)].map((lang) => content[lang]?.trim()).find(Boolean);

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
            <StatCard label={t("home.about.logEntries")} count={data?.log} />
            <StatCard label={t("home.about.prefixes")} count={data?.prefix} max={config?.prefix.max} />
            <StatCard label={t("home.about.scripts")} count={data?.script} max={config?.script.max} />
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
