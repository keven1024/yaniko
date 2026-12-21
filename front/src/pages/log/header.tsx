import { RefreshCw, Search } from "lucide-react";
import { DateTimeRangeField, InputField, MultiSelectField } from "@/components/field";
import AsyncButton from "@/components/async-button";
import { statusFilters } from "./status-filters";

const protoFilters = [
  { value: "http", label: "HTTP" },
  { value: "sse", label: "SSE" },
  { value: "websocket", label: "WebSocket" },
  { value: "grpc", label: "gRPC" },
];

export default function Header({ sources, mutate }: { sources: string[]; mutate: () => Promise<unknown> }) {
  return (
    <>
      <div className="flex items-center gap-2">
        <div className="relative min-w-52 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <InputField name="search" placeholder="Search path, method or status…" aria-label="Search request logs" className="h-8 rounded-lg pl-9" />
        </div>
        <DateTimeRangeField name="dateTimeRange" className="h-8 rounded-lg" align="end" />
        <AsyncButton
          type="button"
          variant="outline"
          size="icon"
          className="size-8 rounded-lg"
          aria-label="Refresh logs"
          title="Refresh logs"
          onClick={async () => {
            await mutate();
          }}
        >
          <RefreshCw />
        </AsyncButton>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <MultiSelectField
          name="source"
          options={sources.map((value) => ({ value, label: value === "session" ? "Current session" : `/${value}` }))}
          placeholder="All sources"
          className="min-h-8 w-52 rounded-lg"
        />
        <MultiSelectField
          name="method"
          options={["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"]}
          placeholder="All methods"
          className="min-h-8 w-40 rounded-lg"
        />
        <MultiSelectField name="status" options={statusFilters} placeholder="All statuses" className="min-h-8 w-52 rounded-lg" />
        <MultiSelectField name="proto" options={protoFilters} placeholder="All protocols" className="min-h-8 w-40 rounded-lg" />
      </div>
    </>
  );
}
