import { ArrowRight, Braces, Cable, Minimize2, FileCode2, Radio, ScrollText, Waves } from "lucide-react";
import { Link } from "react-router";
import { LogoImage } from "@/components/logo";

const examples = [
  {
    icon: Braces,
    title: "HTTP responses",
    description: "Set the status, headers, body and delay in the URL.",
    path: "/c:201/h:X-Test:ok/b:created/d:1",
  },
  {
    icon: Minimize2,
    title: "Compression",
    description: "Test gzip, deflate, Brotli or Zstandard decoding.",
    path: "/b:hello/e:gzip",
  },
  {
    icon: Radio,
    title: "Server-sent events",
    description: "Send timed events and control the heartbeat interval.",
    path: "/sse/b:one:two/d:0:1/ka:15",
  },
  {
    icon: Waves,
    title: "Streaming",
    description: "Deliver a response in chunks, one second apart.",
    path: "/stream/b:hello:world/d:0:1",
  },
  {
    icon: Cable,
    title: "WebSocket",
    description: "Replay timed messages and inspect frames in both directions.",
    origin: location.origin.replace(/^http/, "ws"),
    path: "/ws/b:one:two/d:0:1",
  },
  {
    icon: FileCode2,
    title: "JavaScript",
    description: "Build a response from request data and reuse the script by ID.",
    to: "/script/new",
    action: "Write a script",
  },
];

export default function Home() {
  return (
    <main className="@container min-w-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-5xl px-5 py-8 @2xl:px-12 @2xl:py-16">
        <header className="flex flex-col gap-5 @2xl:flex-row @2xl:items-center @2xl:gap-7">
          <LogoImage className="size-20 rounded-2xl @2xl:size-28 @2xl:rounded-3xl" />
          <div>
            <h1 className="text-4xl font-semibold tracking-tight @2xl:text-5xl">Yaniko</h1>
            <p className="mt-3 max-w-lg leading-6 text-muted-foreground">
              A self-hosted API mock server. Define responses in a URL, test your client and inspect each exchange.
            </p>
          </div>
        </header>

        <div className="mt-10 flex items-center justify-between border-b pb-3 @2xl:mt-14">
          <h2 className="text-lg font-semibold tracking-tight">Try a mock</h2>
          <Link to="/log" className="flex items-center gap-2 text-sm text-muted-foreground hover:text-foreground">
            <ScrollText className="size-4" /> Request log
          </Link>
        </div>
        {examples.map(({ icon: Icon, title, description, origin = location.origin, path, to, action }) => (
          <Link
            key={title}
            to={to ?? `/client?url=${encodeURIComponent(origin + path)}`}
            className="group flex items-center gap-3 border-b py-4 transition-colors hover:bg-muted/50 @2xl:gap-5 @2xl:py-5"
          >
            <Icon className="size-5 shrink-0 self-start text-olive-700 @2xl:self-center" />
            <div className="flex min-w-0 flex-1 flex-col gap-2 @2xl:flex-row @2xl:items-center @2xl:justify-between">
              <div>
                <h3 className="text-sm font-semibold">{title}</h3>
                <p className="mt-1 text-sm text-muted-foreground">{description}</p>
              </div>
              <span className="shrink-0 text-xs text-olive-800">{path ? <code className="break-all">{path}</code> : action}</span>
            </div>
            <ArrowRight className="size-4 shrink-0 text-muted-foreground motion-safe:transition-transform motion-safe:group-hover:translate-x-1" />
          </Link>
        ))}
      </div>
    </main>
  );
}
