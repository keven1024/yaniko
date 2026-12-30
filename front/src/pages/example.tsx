import { ArrowUpRight, Cable, FileCode2, Minimize2, Radio, Timer, Waves } from "lucide-react";
import { Link } from "react-router";
import { useAppConfig } from "@/hooks/use-app";

const examples = [
  {
    icon: Timer,
    title: "Rate limiting",
    description: "Return HTTP 429 with a 5-second retry delay.",
    path: "/c:429/h:Retry-After:5/b:busy",
  },
  {
    icon: Minimize2,
    title: "Compression",
    description: "Send a gzip-compressed response.",
    path: "/b:hello/e:gzip",
  },
  {
    icon: Radio,
    title: "Server-sent events",
    description: "Send two events one second apart.",
    path: "/sse/b:one:two/d:0:1",
  },
  {
    icon: Waves,
    title: "Streaming",
    description: "Stream two chunks with a one-second pause.",
    path: "/stream/b:hello:world/d:0:1",
  },
  {
    icon: Cable,
    title: "WebSocket",
    description: "Receive two messages, then send your own.",
    path: "/ws/b:one:two/d:0:1",
  },
  {
    icon: FileCode2,
    title: "JavaScript",
    description: "Echo the request method and path after one second.",
    to: "/script/new",
  },
];

export default function Examples() {
  const { data } = useAppConfig();
  const base = data?.url?.replace(/\/+$/, "") || location.origin;

  return (
    <section aria-labelledby="examples" className="mt-6">
      <h2 id="examples" className="mb-3 text-lg font-semibold tracking-tight">
        Examples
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
            <code className="mt-auto pt-1 text-xs wrap-anywhere text-olive-800">{path ?? "Open script editor"}</code>
          </Link>
        ))}
      </div>
    </section>
  );
}
