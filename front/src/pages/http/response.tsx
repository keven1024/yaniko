import prettyMilliseconds from "pretty-ms";
import { CircleDashed } from "lucide-react";
import Code from "@/components/code";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";
import { CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockTitle } from "@/components/ui/code-block";

export type HttpResponse = {
  response: globalThis.Response;
  duration: number;
  time: string;
  body: string;
};

type ResponseProps = {
  data: HttpResponse[];
};

function formatJson(value: string) {
  try {
    return JSON.stringify(JSON.parse(value), null, 2);
  } catch {
    return value;
  }
}

function statusTone(status: number) {
  if (status >= 500) return "text-destructive";
  if (status >= 400) return "text-amber-600 dark:text-amber-500";
  if (status >= 300) return "text-sky-600 dark:text-sky-400";
  return "text-emerald-600 dark:text-emerald-500";
}

function formatDuration(duration: number) {
  return prettyMilliseconds(duration, {
    millisecondsDecimalDigits: 0,
    secondsDecimalDigits: 2,
    unitCount: 1,
  });
}

export default function Response({ data }: ResponseProps) {
  const responses = [...data].reverse();
  const latest = responses[0];

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex h-10 shrink-0 items-center gap-2 border-b px-4">
        <span className="text-xs font-medium">Response</span>
        {latest ? (
          <span className="flex items-center gap-1.5 font-mono text-xs">
            <span className={`font-medium ${statusTone(latest.response.status)}`}>{latest.response.status}</span>
            <span className="text-muted-foreground">{latest.response.statusText}</span>
            <span className="text-muted-foreground">·</span>
            <span className="text-muted-foreground">{formatDuration(latest.duration)}</span>
          </span>
        ) : (
          <span className="text-xs text-muted-foreground">No requests yet</span>
        )}
        {data.length > 0 && (
          <span className="ml-auto font-mono text-[11px] text-muted-foreground">{data.length} run{data.length > 1 ? "s" : ""}</span>
        )}
      </div>

      {data.length > 0 ? (
        <div className="min-h-0 flex-1 overflow-y-auto">
          <Accordion multiple defaultValue={["0"]} className="rounded-none border-0">
            {responses.map((item, index) => (
              <AccordionItem
                key={index}
                value={String(index)}
                className="border-b last:border-b-0 data-open:bg-transparent"
              >
                <AccordionTrigger className="items-center gap-3 px-4 py-2.5 hover:no-underline [&_[data-slot=accordion-trigger-icon]]:size-3.5">
                  <span className="flex min-w-0 flex-1 items-center gap-3">
                    <span className={`shrink-0 font-mono text-xs font-medium ${statusTone(item.response.status)}`}>
                      {item.response.status}
                    </span>
                    <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{item.response.statusText || "OK"}</span>
                    <span className="shrink-0 font-mono text-[11px] text-muted-foreground">{formatDuration(item.duration)}</span>
                    <span className="shrink-0 font-mono text-[11px] text-muted-foreground/70">{item.time}</span>
                  </span>
                </AccordionTrigger>
                <AccordionContent className="px-4">
                  <div className="space-y-3 pb-1">
                    <div className="grid grid-cols-[64px_minmax(0,1fr)] gap-x-3 gap-y-1.5">
                      <span className="text-[11px] leading-5 text-muted-foreground">URL</span>
                      <span className="break-all font-mono text-[11px] leading-5">{item.response.url}</span>
                      <span className="text-[11px] leading-5 text-muted-foreground">Headers</span>
                      <div className="space-y-0.5 font-mono text-[11px] leading-5">
                        {[...item.response.headers].length > 0 ? [...item.response.headers].map(([name, headerValue]) => (
                          <div key={name} className="break-all">
                            <span className="text-muted-foreground">{name}:</span> {headerValue}
                          </div>
                        )) : <span className="text-muted-foreground">No response headers</span>}
                      </div>
                    </div>
                    <CodeBlock>
                      <CodeBlockHeader>
                        <CodeBlockTitle>
                          Body
                        </CodeBlockTitle>
                        <CodeBlockActions>
                          <CodeBlockCopyButton value={item.body} />
                        </CodeBlockActions>
                      </CodeBlockHeader>
                      <CodeBlockContent lineNumbers>{item.body}</CodeBlockContent>
                    </CodeBlock>
                  </div>
                </AccordionContent>
              </AccordionItem>
            ))}
          </Accordion>
        </div>
      ) : (
        <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
          <CircleDashed className="size-5 text-muted-foreground/60" />
          <p className="text-xs text-muted-foreground">Send a request to inspect status, headers, timing, and body.</p>
        </div>
      )}
    </div>
  );
}
