import { useState } from "react";
import { X } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import { CodeBlockContent, CodeBlockLine } from "@/components/ui/code-block";

const scripts = [
  {
    title: "Echo request",
    value: `function handle({ method, path }) {
  return {
    status: 200,
    body: [JSON.stringify({ method, path })],
  };
}`,
  },
  {
    title: "Create user",
    value: `function handle({ body }) {
  return {
    status: 201,
    body: [JSON.stringify({ id: 42, body })],
  };
}`,
  },
  {
    title: "Rate limit",
    value: `function handle() {
  return {
    status: 429,
    headers: { "Retry-After": "60" },
    body: ["Too many requests"],
  };
}`,
  },
  {
    title: "Delayed response",
    value: `function handle() {
  return {
    status: 200,
    delay: 1500,
    body: ["Ready"],
  };
}`,
  },
];

export default function Library() {
  const [prefixes, setPrefixes] = useState(["r8Tq4vK2mZ", "Yk6pN3wH9s", "B2dX7aL5cF", "m9Rz3Qj8Wt"]);

  return (
    <main className="flex min-w-0 flex-1 flex-col gap-8 overflow-y-auto p-5 md:p-8">
      <h1 className="text-2xl font-semibold tracking-tight">Library</h1>
      <section className="space-y-3">
        <h2 className="text-base font-semibold">Prefixes</h2>
        <div className="flex flex-wrap gap-2">
          {prefixes.map((prefix) => (
            <Badge key={prefix} variant="secondary" className="h-8 gap-2 pr-1 pl-3 font-mono">
              {prefix}
              <button
                type="button"
                aria-label={`Delete prefix ${prefix}`}
                onClick={() => setPrefixes((items) => items.filter((item) => item !== prefix))}
                className="grid size-6 cursor-pointer place-items-center rounded-full text-muted-foreground hover:bg-destructive/10 hover:text-destructive focus-visible:ring-2"
              >
                <X className="size-3.5" />
              </button>
            </Badge>
          ))}
          {!prefixes.length && <p className="text-sm text-muted-foreground">No prefixes</p>}
        </div>
      </section>
      <section className="space-y-3">
        <h2 className="text-base font-semibold">Scripts</h2>
        <div className="flex flex-wrap gap-2">
          {scripts.map((script) => (
            <ScriptCard key={script.title} {...script} />
          ))}
        </div>
      </section>
    </main>
  );
}

function ScriptCard({ title, value }: { title: string; value: string }) {
  const lines = useHighlightedCode(value, "js");

  return (
    <div className="group flex w-32 flex-col gap-1 rounded-lg p-2 transition-colors hover:bg-muted/50">
      <CodeBlockContent
        wrap
        lineNumbers
        className="h-16 overflow-hidden rounded-md border p-1 text-[0.2rem] transition-colors group-hover:border-foreground/20"
      >
        {lines.map((line, index) => (
          <CodeBlockLine key={index} className="mx-0 px-0 before:min-w-2 in-data-numbered:gap-x-1">
            {line}
          </CodeBlockLine>
        ))}
      </CodeBlockContent>
      <div className="truncate text-center text-xs transition-colors group-hover:text-foreground" title={title}>
        {title}
      </div>
    </div>
  );
}
