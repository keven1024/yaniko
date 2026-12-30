import type { ComponentProps } from "react";
import dayjs from "dayjs";
import { ArrowDown, ArrowUp, Braces, CircleDot, CircleOff, List } from "lucide-react";
import prettyBytes from "pretty-bytes";
import prettyMilliseconds from "pretty-ms";
import CountUp from "@/components/CountUp";
import Code from "@/components/code";
import { SelectControl } from "@/components/field";
import { HeaderTable, StatusPill } from "@/components/log/detail";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import { SelectItem, SelectValue } from "@/components/ui/select";
import { formatJson } from "@/utils/format";
import EmptyState from "./empty-state";
import type { ResponseResult } from "./use-request";

const eventIcons = {
  in: <ArrowDown aria-label="Received" className="size-4 shrink-0 text-emerald-600" />,
  out: <ArrowUp aria-label="Sent" className="size-4 shrink-0 text-sky-600" />,
  connect: <CircleDot aria-label="Connected" className="size-4 shrink-0 text-emerald-600" />,
  disconnect: <CircleOff aria-label="Disconnected" className="size-4 shrink-0 text-muted-foreground" />,
};

type ResponseProps = { result?: ResponseResult; view: string };

function ViewLabel({ value }: { value: string }) {
  const Com = value === "Body" ? Braces : List;

  return (
    <>
      <Com className="self-center" aria-hidden />
      {value}
    </>
  );
}

function ViewItem({ value, ...props }: ComponentProps<typeof SelectItem>) {
  return (
    <SelectItem value={value} {...props}>
      <ViewLabel value={value} />
    </SelectItem>
  );
}

type ResponseHeaderProps = Pick<ResponseProps, "result"> & Required<Pick<ComponentProps<typeof SelectControl>, "value" | "onChange">>;

export function ResponseHeader({ result, ...props }: ResponseHeaderProps) {
  if (result?.protocol === "ws") {
    const { length } = result.data;
    return (
      <span className="font-mono text-xs text-muted-foreground">
        {length === 1000 && "Latest "}
        {length} events
      </span>
    );
  }

  const { status, duration, size } = result ?? { status: 0, duration: 0, size: 0 };
  return (
    <div className="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-2">
      <SelectControl aria-label="Response view" options={[{ value: "Body" }, { value: "Header" }]} component={ViewItem} {...props}>
        {({ value }) => (
          <SelectValue>
            <ViewLabel value={value} />
          </SelectValue>
        )}
      </SelectControl>
      {result && (
        <div className="flex items-center gap-2 text-xs tabular-nums text-muted-foreground">
          <StatusPill status={status} /> ·
          <CountUp to={duration} duration={0.3} format={(ms) => prettyMilliseconds(ms, { millisecondsDecimalDigits: 2, unitCount: 1 })} /> ·
          <CountUp to={size} duration={0.3} format={(bytes) => prettyBytes(Math.round(bytes))} />
        </div>
      )}
    </div>
  );
}

export function Response({ result, view }: ResponseProps) {
  if (!result) {
    return <EmptyState>No response yet.</EmptyState>;
  }
  if (view === "Header" && result.protocol !== "ws") {
    return (
      <div className="p-4">
        <HeaderTable label="Response" headers={Array.from(result.headers)} />
      </div>
    );
  }
  const { protocol, data } = result;
  if (protocol === "sse" || protocol === "ws") {
    if (!data.length) {
      return <p className="p-4 font-mono text-xs text-muted-foreground">No events yet.</p>;
    }

    return (
      <Accordion multiple className="shrink-0 rounded-none border-0 font-mono">
        {data.toReversed().map(({ id, type, body, createdAt }) => (
          <AccordionItem key={id} value={id}>
            <AccordionTrigger className="min-w-0 items-center gap-3 px-4 hover:no-underline">
              {eventIcons[type]}
              <span className="flex-1 truncate">{body || "(empty)"}</span>
              <span className="shrink-0 text-muted-foreground">{dayjs(createdAt).format("HH:mm:ss.SSS")}</span>
            </AccordionTrigger>
            <AccordionContent className="pr-2 pb-2 pl-9">
              <Code value={formatJson(body || "(empty)")} language="json" title="Event body" />
            </AccordionContent>
          </AccordionItem>
        ))}
      </Accordion>
    );
  }

  if (!data) {
    return <p className="p-4 text-muted-foreground">Empty response body</p>;
  }

  return (
    <div className="p-4">
      <Code value={formatJson(data)} language="json" title="Response body" />
    </div>
  );
}
