import { ArrowUpRight, Cable, FileCode2, Minimize2, Radio, Timer, Waves } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { useAppConfig } from "@/hooks/use-app";

function useExamples() {
  const { t } = useTranslation();
  return [
    {
      icon: Timer,
      title: t("home.examples.rateLimiting.title"),
      description: t("home.examples.rateLimiting.description"),
      path: "/c:429/h:Retry-After:5/b:busy",
    },
    {
      icon: Minimize2,
      title: t("home.examples.compression.title"),
      description: t("home.examples.compression.description"),
      path: "/b:hello/e:gzip",
    },
    {
      icon: Radio,
      title: t("home.examples.sse.title"),
      description: t("home.examples.sse.description"),
      path: "/sse/b:one:two/d:0:1",
    },
    {
      icon: Waves,
      title: t("home.examples.streaming.title"),
      description: t("home.examples.streaming.description"),
      path: "/stream/b:hello:world/d:0:1",
    },
    {
      icon: Cable,
      title: t("home.examples.websocket.title"),
      description: t("home.examples.websocket.description"),
      path: "/ws/b:one:two/d:0:1",
    },
    {
      icon: FileCode2,
      title: t("home.examples.javascript.title"),
      description: t("home.examples.javascript.description"),
      to: "/script/new",
    },
  ];
}

export default function Examples() {
  const { t } = useTranslation();
  const examples = useExamples();
  const { data } = useAppConfig();
  const base = data?.url?.replace(/\/+$/, "") || location.origin;

  return (
    <section aria-labelledby="examples" className="mt-6">
      <h2 id="examples" className="mb-3 text-lg font-semibold tracking-tight">
        {t("home.examples.title")}
      </h2>
      <div className="grid gap-2 @lg:grid-cols-2 @lg:gap-3 @4xl:grid-cols-3">
        {examples.map(({ icon: Icon, title, description, path, to }) => (
          <Link
            key={title}
            to={to ?? `/client?url=${encodeURIComponent((path.startsWith("/ws/") ? base.replace(/^http/i, "ws") : base) + path)}`}
            className="group flex min-w-0 flex-col gap-2 rounded-lg bg-muted/60 p-3 transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring @lg:p-4"
          >
            <h3 className="flex items-center gap-2 text-sm font-semibold">
              <Icon className="size-4 text-olive-700" />
              {title}
              <ArrowUpRight className="ml-auto size-4 text-muted-foreground group-hover:text-foreground" />
            </h3>
            <p className="text-sm text-muted-foreground">{description}</p>
            <code className="mt-auto pt-1 wrap-anywhere text-xs text-olive-800">{path ?? t("home.examples.scriptEditor")}</code>
          </Link>
        ))}
      </div>
    </section>
  );
}
