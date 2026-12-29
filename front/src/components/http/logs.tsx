import { useEffect, useState } from "react";
import dayjs from "dayjs";
import prettyMilliseconds from "pretty-ms";
import { CircleDashed, RefreshCw } from "lucide-react";
import AsyncButton from "@/components/async-button";
import LogDetail, { StatusPill, type RequestLog } from "@/components/log/detail";
import { Skeleton } from "@/components/ui/skeleton";
import { toast } from "@/components/ui/toast";

type LogsHeaderProps = {
  count: number;
  isLoading: boolean;
  onRefresh: () => Promise<unknown>;
};

export function LogsHeader({ count, isLoading, onRefresh }: LogsHeaderProps) {
  return (
    <>
      {count > 0 && (
        <span className="font-mono text-xs text-muted-foreground">
          {count} run{count > 1 ? "s" : ""}
        </span>
      )}
      <AsyncButton
        type="button"
        variant="ghost"
        size="icon"
        className="size-7 rounded-lg text-muted-foreground"
        aria-label="Refresh logs"
        title="Refresh logs"
        disabled={isLoading}
        onClick={async () => {
          await onRefresh();
        }}
      >
        <RefreshCw />
      </AsyncButton>
    </>
  );
}

type LogsProps = {
  data: RequestLog[];
  error?: Error;
  isLoading: boolean;
};

export function Logs({ data, error, isLoading }: LogsProps) {
  const [selected, setSelected] = useState<string | null>(null);

  useEffect(() => {
    if (error) toast.add({ type: "error", title: "Could not load request logs." });
  }, [error]);

  if (!data.length) {
    if (isLoading && !error) {
      return (
        <div role="status" aria-label="Loading request logs" className="min-h-0 overflow-hidden">
          {Array.from({ length: 6 }, (_, index) => (
            <div key={index} className="flex items-center gap-3 border-b px-4 py-2">
              <Skeleton className="h-5 w-10 rounded-full" />
              <Skeleton className="mr-auto h-3 w-2/5" />
              <Skeleton className="h-3 w-12" />
              <Skeleton className="h-3 w-22" />
            </div>
          ))}
        </div>
      );
    }

    return (
      <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
        <CircleDashed className="size-5 text-muted-foreground/60" />
        <p className="text-xs text-muted-foreground">No requests recorded since opening this page.</p>
      </div>
    );
  }

  return (
    <>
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
      <LogDetail id={selected} onOpenChange={(open) => !open && setSelected(null)} />
    </>
  );
}
