import { Link } from "react-router";
import { ArrowRight, Braces, Cable, Zap } from "lucide-react";
import { Button } from "@/components/ui/button";

const destinations = [
  {
    title: "HTTP workbench",
    description: "Shape a mock response, send a request, and inspect the result.",
    href: "/http",
    icon: Braces,
    label: "HTTP",
  },
  {
    title: "WebSocket workbench",
    description: "Open a live connection and explore messages as they arrive.",
    href: "/websocket",
    icon: Cable,
    label: "WS",
  },
];

export default function Home() {
  return (
    <main className="min-w-0 flex-1 overflow-y-auto bg-muted/20">
      <div className="mx-auto flex w-full max-w-6xl flex-col gap-12 px-6 py-10 md:px-10 md:py-14">
        <header className="flex items-center gap-2 text-sm text-muted-foreground">
          <span className="flex size-7 items-center justify-center rounded-lg bg-primary/15 text-primary">
            <Zap className="size-4" />
          </span>
          API mock &amp; testing workspace
        </header>

        <section className="max-w-3xl space-y-6">
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-primary">
            Welcome to Yaniko
          </p>
          <h1 className="text-4xl font-semibold tracking-tight md:text-6xl">
            Build a response.
            <br />
            <span className="text-muted-foreground">See what comes back.</span>
          </h1>
          <p className="max-w-2xl text-base leading-7 text-muted-foreground md:text-lg">
            A lightweight workspace for trying HTTP mocks and WebSocket flows.
            Configure a response, send a request, and inspect the exchange in one place.
          </p>
          <div className="flex flex-wrap gap-3">
            <Button render={<Link to="/http" />}>
              Open HTTP workbench <ArrowRight />
            </Button>
            <Button variant="outline" render={<Link to="/websocket" />}>
              Try WebSocket
            </Button>
          </div>
        </section>

        <section className="grid gap-4 md:grid-cols-2" aria-label="Workbenches">
          {destinations.map(({ title, description, href, icon: Icon, label }) => (
            <Link
              key={href}
              to={href}
              className="group rounded-2xl border bg-background p-6 transition-colors hover:border-primary/40 hover:bg-primary/[0.02] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <div className="flex items-start justify-between">
                <span className="flex size-11 items-center justify-center rounded-xl bg-muted text-foreground">
                  <Icon className="size-5" />
                </span>
                <span className="font-mono text-xs text-muted-foreground">{label}</span>
              </div>
              <h2 className="mt-8 text-lg font-semibold">{title}</h2>
              <p className="mt-2 max-w-md text-sm leading-6 text-muted-foreground">
                {description}
              </p>
              <div className="mt-6 flex items-center gap-2 text-sm font-medium text-primary">
                Open workbench <ArrowRight className="size-4 transition-transform group-hover:translate-x-1" />
              </div>
            </Link>
          ))}
        </section>

        <footer className="border-t pt-5 text-xs text-muted-foreground">
          Start with a transport from the sidebar. Your requests run against the configured Yaniko backend.
        </footer>
      </div>
    </main>
  );
}
