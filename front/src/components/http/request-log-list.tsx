import { useState } from "react";
import dayjs from "dayjs";
import prettyMilliseconds from "pretty-ms";
import { CircleDashed, RefreshCw } from "lucide-react";
import AsyncButton from "@/components/async-button";
import LogDetail, { StatusPill } from "@/pages/log/detail";
import type { RequestLog } from "@/pages/log/types";

type RequestLogListProps = {
  data: RequestLog[];
  error?: Error;
  isLoading: boolean;
  onRefresh: () => Promise<unknown>;
};

export default function RequestLogList({ data, error, isLoading, onRefresh }: RequestLogListProps) {
  const [selected, setSelected] = useState<string | null>(null);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex h-10 shrink-0 items-center gap-2 border-b px-4">
        <span className="mr-auto text-sm font-medium">Response</span>
        {data.length > 0 && (
          <span className="font-mono text-xs text-muted-foreground">
            {data.length} run{data.length > 1 ? "s" : ""}
          </span>
        )}
        <AsyncButton
          type="button"
          variant="ghost"
          size="icon"
          className="size-7 rounded-lg text-muted-foreground"
          aria-label="Refresh responses"
          title="Refresh responses"
          disabled={isLoading}
          onClick={async () => {
            await onRefresh();
          }}
        >
          <RefreshCw />
        </AsyncButton>
      </div>
      {error && (
        <p role="alert" className="p-4 text-xs text-destructive">
          Could not load request logs.
        </p>
      )}
      {data.length > 0 ? (
        <div className="min-h-0 flex-1 overflow-y-auto">
          {data.map(({ id, status, method, path, duration, created_at }) => (
            <button
              key={id}
              type="button"
              onClick={() => setSelected(id)}
              className="flex w-full cursor-pointer items-center gap-3 border-b px-4 py-2 text-left font-mono text-xs hover:bg-muted/50"
            >
              <StatusPill status={status} />
              <span className="min-w-0 flex-1 truncate">
                {method} {path}
              </span>
              <span className="shrink-0 text-muted-foreground">
                {duration == null ? "—" : prettyMilliseconds(duration, { millisecondsDecimalDigits: 2, unitCount: 1 })}
              </span>
              <span className="shrink-0 text-muted-foreground/70">{dayjs(created_at).format("HH:mm:ss.SSS")}</span>
            </button>
          ))}
        </div>
      ) : (
        !error && (
          <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
            <CircleDashed className="size-5 text-muted-foreground/60" />
            <p className="text-xs text-muted-foreground">{isLoading ? "Loading request logs…" : "No requests recorded since opening this page."}</p>
          </div>
        )
      )}
      <LogDetail entry={selected ? (data.find(({ id }) => id === selected) ?? null) : null} onOpenChange={(open) => !open && setSelected(null)} />
    </div>
  );
}
