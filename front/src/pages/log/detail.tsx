import dayjs from "dayjs";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet";
import Code from "@/components/code";
import { formatJson } from "@/utils/format";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";
import type { RequestLog } from "./types";

type LogDetailProps = {
  entry: RequestLog | null;
  onOpenChange: (open: boolean) => void;
};

export default function LogDetail({ entry, onOpenChange }: LogDetailProps) {
  const headers = Object.entries(entry?.payload?.header ?? {});
  const body = entry?.payload?.body;
  // Binary bodies only carry metadata (mime_type/size/ext), so fall back to the whole object.
  const bodyValue = body && "content" in body ? body.content : body;
  const bodyLanguage = body?.type === "text" ? "text" : "json";

  return (
    <Sheet open={Boolean(entry)} onOpenChange={onOpenChange}>
      <SheetContent side="right" className="w-full gap-0 overflow-y-auto p-0 sm:max-w-xl!">
        {entry && (
          <>
            <SheetHeader className="gap-3 border-b pr-14">
              <div className="flex items-center gap-2">
                <span className="font-mono text-xs font-semibold">{entry.method}</span>
                <StatusPill status={entry.status} />
              </div>
              <SheetTitle className="break-all font-mono text-sm leading-6">{entry.path}</SheetTitle>
              <SheetDescription>
                {dayjs(entry.created_at).format("YYYY-MM-DD HH:mm:ss.SSS")} · {entry.protocol.toUpperCase()}
              </SheetDescription>
            </SheetHeader>

            <div className="space-y-6 p-6">
              <dl className="grid grid-cols-[6rem_1fr] gap-x-3 gap-y-2 text-xs">
                <dt className="text-muted-foreground">Path</dt>
                <dd className="break-all font-mono">{entry.path}</dd>
                <dt className="text-muted-foreground">Status</dt>
                <dd>{entry.status}</dd>
                <dt className="text-muted-foreground">Protocol</dt>
                <dd className="uppercase">{entry.protocol}</dd>
                <dt className="text-muted-foreground">IP</dt>
                <dd className="font-mono">{entry.ip}</dd>
                <dt className="text-muted-foreground">Time</dt>
                <dd className="font-mono tabular-nums">{dayjs(entry.created_at).format("YYYY-MM-DD HH:mm:ss.SSS")}</dd>
              </dl>

              <section className="space-y-2">
                <h2 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">Request headers</h2>
                {headers.length > 0 ? (
                  <ul className="space-y-1 rounded-xl border bg-muted/30 p-3 font-mono text-xs">
                    {headers.map(([name, value]) => (
                      <li key={name} className="break-all">
                        <span className="text-muted-foreground">{name}:</span> {value}
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-xs text-muted-foreground">No request headers.</p>
                )}
              </section>

              <section className="space-y-2">
                <h2 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">Request body</h2>
                {body?.type ? (
                  <Code value={formatJson(bodyValue)} language={bodyLanguage} title={`${body.type} body`} />
                ) : (
                  <p className="text-xs text-muted-foreground">No request body.</p>
                )}
              </section>
            </div>
          </>
        )}
      </SheetContent>
    </Sheet>
  );
}

function statusClass(status: number) {
  if (status >= 500) return "border-rose-600/25 bg-rose-500/10 text-rose-700 dark:text-rose-400";
  if (status >= 400) return "border-amber-600/25 bg-amber-500/10 text-amber-700 dark:text-amber-400";
  if (status >= 300) return "border-sky-600/25 bg-sky-500/10 text-sky-700 dark:text-sky-400";
  return "border-emerald-600/25 bg-emerald-500/10 text-emerald-700 dark:text-emerald-400";
}

export function StatusPill({ status }: { status: number }) {
  return (
    <Badge variant="outline" className={cn("rounded-md px-1.5 font-mono text-[11px] font-semibold", statusClass(status))}>
      {status}
    </Badge>
  );
}
