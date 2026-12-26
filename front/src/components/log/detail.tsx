import type { ComponentProps } from "react";
import useSWR from "swr";
import dayjs from "dayjs";
import prettyMilliseconds from "pretty-ms";
import { CircleCheck, CircleSlash, CircleX, Minus } from "lucide-react";
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from "@/components/ui/sheet";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import Code from "@/components/code";
import { CodeBlockCopyButton } from "@/components/ui/code-block";
import { formatJson } from "@/utils/format";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableRow } from "@/components/ui/table";
import { api } from "@/lib/api";
import { cn } from "@/lib/utils";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import Interactions, { type Interaction } from "./interactions";

export type LogMessage<T = unknown> = {
  header?: Record<string, string>;
  body?: T;
};

export type RequestLog = {
  id: string;
  method: string;
  protocol: string;
  duration: number | null;
  outcome: "completed" | "aborted" | "failed" | null;
  status: number;
  path: string;
  ip: string;
  interactions: Interaction[];
  payload: { request: LogMessage<{ type?: string; content?: unknown } | null>; respond: LogMessage } | null;
  created_at: number;
};

const outcomes = {
  completed: { icon: CircleCheck, label: "Completed", color: "text-emerald-600 dark:text-emerald-400" },
  aborted: { icon: CircleSlash, label: "Aborted", color: "text-amber-600 dark:text-amber-400" },
  failed: { icon: CircleX, label: "Failed", color: "text-amber-600 dark:text-amber-400" },
  unknown: { icon: Minus, label: "No outcome recorded", color: "text-muted-foreground" },
};

export function Outcome({ value, iconOnly }: { value: RequestLog["outcome"]; iconOnly?: boolean }) {
  const { icon: Icon, label, color } = outcomes[value ?? "unknown"];
  return iconOnly ? (
    <Tooltip>
      <TooltipTrigger render={<span role="img" tabIndex={0} />} aria-label={label} className="mx-auto block w-fit">
        <Icon className={cn("size-4", color)} />
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  ) : (
    <span className={cn("inline-flex items-center gap-1 text-xs font-medium", color)}>
      <Icon className="size-4" />
      {label}
    </span>
  );
}

type LogDetailProps = Omit<ComponentProps<typeof Sheet>, "id" | "open" | "defaultOpen" | "children"> & {
  id: string | null;
};

export default function LogDetail({ id, ...props }: LogDetailProps) {
  return (
    <Sheet open={Boolean(id)} {...props}>
      <SheetContent side="right" className="w-full gap-0 overflow-y-auto p-0 sm:max-w-xl!">
        {id && <LogDetailContent id={id} />}
      </SheetContent>
    </Sheet>
  );
}

function LogDetailContent({ id }: { id: string }) {
  const { data: entry, error } = useSWR(`/log/${encodeURIComponent(id)}`, api<RequestLog>);

  if (!entry && error) {
    return (
      <SheetHeader>
        <SheetTitle>Request log</SheetTitle>
        <SheetDescription>Could not load request log.</SheetDescription>
      </SheetHeader>
    );
  }

  if (!entry) return <LogDetailSkeleton />;

  const { request, respond } = entry.payload ?? {};
  return (
    <>
      <SheetHeader className="gap-2 border-b p-4 pr-14">
        <div className="flex flex-wrap items-center gap-2">
          <span className="font-mono text-xs font-semibold">{entry.method}</span>
          <StatusPill status={entry.status} />
        </div>
        <SheetTitle className="break-all font-mono text-sm leading-6">{entry.path}</SheetTitle>
        <SheetDescription className="flex flex-wrap items-center gap-1 text-xs">
          <Outcome value={entry.outcome} /> · <span>{dayjs(entry.created_at).format("YYYY-MM-DD HH:mm:ss.SSS")}</span> ·
          <span>{entry.protocol.toUpperCase()}</span> ·
          <span className="font-mono tabular-nums">
            {entry.duration == null ? "—" : prettyMilliseconds(entry.duration, { millisecondsDecimalDigits: 2, unitCount: 1 })}
          </span>
        </SheetDescription>
      </SheetHeader>

      <Accordion multiple defaultValue={["Request", "Response"]} className="shrink-0 rounded-none border-0">
        <MessageDetail label="Request" {...request} />
        {respond && <MessageDetail label="Response" {...respond} />}
        <Interactions interactions={entry.interactions} />
      </Accordion>
    </>
  );
}

function LogDetailSkeleton() {
  return (
    <div aria-busy="true" className="motion-reduce:**:animate-none">
      <SheetHeader className="gap-2 border-b p-4 pr-14">
        <SheetTitle className="sr-only">Request log</SheetTitle>
        <SheetDescription className="sr-only">Loading request log…</SheetDescription>
        <div className="flex gap-2">
          <Skeleton className="h-5 w-12" />
          <Skeleton className="h-5 w-9" />
        </div>
        <Skeleton className="h-6 w-4/5" />
        <Skeleton className="h-4 w-2/3" />
      </SheetHeader>
      {["Request", "Response"].map((label) => (
        <div key={label} aria-hidden="true" className="space-y-4 p-4 not-last:border-b">
          <Skeleton className="h-4 w-16" />
          <div className="grid grid-cols-[2fr_3fr] gap-3">
            {["w-2/3", "w-full", "w-1/2", "w-3/4", "w-4/5", "w-2/5"].map((width) => (
              <Skeleton key={width} className={cn("h-4", width)} />
            ))}
          </div>
          <Skeleton className="h-24 w-full" />
        </div>
      ))}
    </div>
  );
}

function MessageDetail({
  label,
  header,
  body,
}: ({ label: "Request" } & NonNullable<RequestLog["payload"]>["request"]) | ({ label: "Response" } & LogMessage)) {
  const bodyValue = label === "Request" && body && "content" in body ? body.content : body;
  const type = label === "Request" ? body?.type : "json";

  return (
    <AccordionItem value={label} className="px-2 data-open:bg-transparent">
      <AccordionTrigger className="border-x-0 py-3">{label}</AccordionTrigger>
      <AccordionContent className="space-y-4">
        <section className="space-y-2">
          <h2 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">Headers</h2>
          <HeaderTable label={label} headers={Object.entries(header ?? {})} />
        </section>

        <section className="space-y-2">
          <h2 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">Body</h2>
          {body != null ? (
            <Code
              value={label === "Response" ? JSON.stringify(body, null, 2) : type === "text" ? String(bodyValue) : formatJson(bodyValue)}
              language={type === "text" ? "text" : "json"}
              title={`${type} body`}
            />
          ) : (
            <p className="text-xs text-muted-foreground">No {label.toLowerCase()} body.</p>
          )}
        </section>
      </AccordionContent>
    </AccordionItem>
  );
}

export function HeaderTable({ label, headers }: { label: "Request" | "Response"; headers: [string, string][] }) {
  if (!headers.length) return <p className="text-xs text-muted-foreground">No {label.toLowerCase()} headers.</p>;

  return (
    <div className="overflow-hidden">
      <Table aria-label={`${label} headers`} className="table-fixed font-mono text-xs">
        <TableBody>
          {headers.map(([name, value]) => (
            <TableRow key={name}>
              <TableHead scope="row" className="h-auto w-2/5 bg-muted/30 py-2 align-top wrap-anywhere whitespace-normal text-muted-foreground">
                {name}
              </TableHead>
              <TableCell className="align-top">
                <div className="flex items-start gap-2">
                  <span className="flex-1 wrap-anywhere whitespace-pre-wrap">{value}</span>
                  <CodeBlockCopyButton value={value} title={`Copy ${name} value`} className="-my-1 text-muted-foreground" />
                </div>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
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
