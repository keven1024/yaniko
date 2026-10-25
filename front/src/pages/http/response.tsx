import prettyMilliseconds from "pretty-ms";
import Code from "@/components/code";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";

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

export default function Response({ data }: ResponseProps) {
  const responses = [...data].reverse();

  return (
    <section className="min-h-96 min-w-0 flex-1 rounded-2xl border bg-background p-5 shadow-sm md:p-6">
      <div className="flex items-center justify-between border-b pb-4">
        <div>
          <h2 className="text-sm font-semibold">Response</h2>
          <p className="mt-1 text-xs text-muted-foreground">Your response details will appear here.</p>
        </div>
        <span className="rounded-full bg-muted px-2.5 py-1 text-xs text-muted-foreground">Ready</span>
      </div>
      {data.length > 0 ? (
        <div className="overflow-auto pt-5">
          <Accordion multiple defaultValue={["0"]}>
          {responses.map((item, index) => (
            <AccordionItem key={index} value={String(index)}>
              <AccordionTrigger className="items-center px-3 py-3 no-underline hover:no-underline">
                <span className="flex min-w-0 flex-1 items-center gap-3">
                  <span className={`shrink-0 rounded-full px-2.5 py-1 text-xs font-medium ${item.response.status >= 400 ? "bg-amber-500/10 text-amber-700" : "bg-emerald-500/10 text-emerald-700"}`}>
                    {`${item.response.status} ${item.response.statusText}`}
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground">{prettyMilliseconds(item.duration, { millisecondsDecimalDigits: 3, secondsDecimalDigits: 3, unitCount: 1 })}</span>
                  <span className="ml-auto shrink-0 font-mono text-[11px] text-muted-foreground">{item.time}</span>
                </span>
              </AccordionTrigger>
              <AccordionContent className="px-3">
                <div className="space-y-4">
                  <div className="space-y-2">
                    <p className="text-xs font-medium text-muted-foreground">Response URL</p>
                    <p className="break-all font-mono text-[11px] text-muted-foreground">{item.response.url}</p>
                  </div>
                  <div className="space-y-2">
                    <p className="text-xs font-medium text-muted-foreground">Response headers</p>
                    <div className="rounded-xl bg-muted/60 p-3 font-mono text-xs">
                      {[...item.response.headers].length > 0 ? [...item.response.headers].map(([name, headerValue]) => (
                        <div key={name} className="break-all"><span className="text-muted-foreground">{name}:</span> {headerValue}</div>
                      )) : <span className="text-muted-foreground">No response headers</span>}
                    </div>
                  </div>
                  <div className="space-y-2">
                    <p className="text-xs font-medium text-muted-foreground">Response body</p>
                    <Code value={formatJson(item.body)} lang="json" />
                  </div>
                </div>
              </AccordionContent>
            </AccordionItem>
          ))}
          </Accordion>
        </div>
      ) : (
        <div className="flex min-h-72 flex-col items-center justify-center text-center">
          <p className="mt-4 text-sm font-medium">Ready to send</p>
          <p className="mt-1 max-w-xs text-xs leading-5 text-muted-foreground">Send a request to see status, headers, timing, and response body.</p>
        </div>
      )}
    </section>
  );
}
