import { md5 } from "js-md5";
import { Globe, Mail, UserRound } from "lucide-react";
import Markdown from "react-markdown";
import CountUp from "@/components/CountUp";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { useAppBasicStat, useAppConfig } from "@/hooks/use-app";

const author = { name: "keven", email: "hi@keven.fyi", url: "https://keven.fyi", avatar: "" };

const cards = "grid gap-2 @lg:gap-3 @4xl:grid-cols-[minmax(16rem,1.5fr)_3fr]";
const adminCard = "flex min-w-0 items-center gap-3 rounded-lg bg-muted/60 p-3 @lg:p-4";
const totals = "grid grid-cols-3 gap-2 @lg:gap-3";
const statCard = "flex flex-col justify-between rounded-lg bg-muted/60 p-3 @lg:p-4";

function Administrator({ about }: { about?: typeof author | null }) {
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
        <p className="text-xs text-muted-foreground">{admin ? "Instance administrator" : "Author"}</p>
        <div className="mt-1 flex flex-wrap items-center gap-x-1">
          {name && <span className="mr-1 text-base font-semibold wrap-anywhere">{name}</span>}
          {email && (
            <a className="rounded-md p-1 text-muted-foreground hover:text-foreground" href={`mailto:${email}`} aria-label={email} title={email}>
              <Mail className="size-4" />
            </a>
          )}
          {/^https?:\/\//i.test(url) && (
            <a
              className="rounded-md p-1 text-muted-foreground hover:text-foreground"
              href={url}
              target="_blank"
              rel="noreferrer"
              aria-label={url}
              title={url}
            >
              <Globe className="size-4" />
            </a>
          )}
        </div>
      </div>
    </>
  );
}

export default function InstanceAbout() {
  const { data: config, isLoading: loadingConfig } = useAppConfig();
  const { data, error, mutate, isLoading: loadingStats } = useAppBasicStat();

  if (loadingConfig || loadingStats) {
    return (
      <section aria-label="Instance information" aria-busy="true" className="mt-10 @2xl:mt-14">
        <div className={cards}>
          <div className={adminCard}>
            <Skeleton className="size-10 shrink-0 rounded-full bg-foreground/10" />
            <div className="flex h-11 flex-1 flex-col justify-center gap-2">
              <Skeleton className="h-3 w-32 max-w-full bg-foreground/10" />
              <Skeleton className="h-4 w-24 max-w-full bg-foreground/10" />
            </div>
          </div>
          <div className={totals}>
            {["log", "prefix", "script"].map((key) => (
              <div key={key} className={statCard}>
                <Skeleton className="my-0.5 h-3 w-16 max-w-full bg-foreground/10" />
                <Skeleton className="mt-2.5 h-6 w-2/3 bg-foreground/10 @lg:h-7 @5xl:h-8" />
              </div>
            ))}
          </div>
        </div>
      </section>
    );
  }

  const content = config?.about?.content ?? {};
  const markdown = [...navigator.languages.flatMap((lang) => [lang, lang.split("-")[0]]), "en", ...Object.keys(content)]
    .map((lang) => content[lang]?.trim())
    .find(Boolean);

  return (
    <section aria-label="Instance information" className="mt-10 space-y-4 @2xl:mt-14">
      <div className={cards}>
        <div className={adminCard}>
          <Administrator about={config?.about} />
        </div>
        {!data && error ? (
          <button className="text-sm text-muted-foreground underline" onClick={() => mutate()}>
            Couldn’t load instance totals. Retry
          </button>
        ) : (
          <dl className={totals}>
            {[
              ["Log entries", data?.log],
              ["Prefixes", data?.prefix, config?.prefix.max],
              ["Scripts", data?.script, config?.script.max],
            ].map(([label, count, max]) => (
              <div key={label} className={statCard}>
                <dt className="flex min-h-5 flex-wrap items-center justify-between gap-x-1 gap-y-0.5 text-xs text-muted-foreground">
                  {label}
                  {typeof max === "number" && (
                    <Badge
                      variant="outline"
                      title={`Max ${max.toLocaleString()} per session`}
                      className="h-auto max-w-full px-1.5 text-muted-foreground tabular-nums whitespace-normal wrap-anywhere"
                    >
                      {max.toLocaleString()}/session
                    </Badge>
                  )}
                </dt>
                <dd className="mt-2 text-base font-semibold tracking-tight wrap-anywhere tabular-nums @lg:text-xl @5xl:text-2xl">
                  {typeof count === "number" ? <CountUp to={count} duration={0.6} format={(value) => Math.round(value).toLocaleString()} /> : "-"}
                </dd>
              </div>
            ))}
          </dl>
        )}
      </div>
      {markdown && (
        <Accordion className="rounded-xl">
          <AccordionItem className="data-open:bg-transparent">
            <AccordionTrigger className="items-center px-4 py-3 text-sm focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring @2xl:px-6">
              About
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
