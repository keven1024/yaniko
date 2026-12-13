import type { ReactTable } from "@tanstack/react-table";
import { Search } from "lucide-react";
import type { UseFormReturn } from "react-hook-form";
import type { DateTimeRange } from "@/components/date-time-range-picker";
import { DateTimeRangeField, MultiSelectField } from "@/components/field";
import HookForm from "@/components/field/hook-form";
import { Input } from "@/components/ui/input";
import type { features } from "./columns";
import { statusFilters } from "./status-filters";
import type { RequestLog } from "./types";

export type LogFilters = {
  method: string[];
  status: string[];
  proto: string[];
  dateTimeRange: DateTimeRange;
};

type HeaderProps = {
  table: Pick<ReactTable<typeof features, RequestLog>, "Subscribe" | "setGlobalFilter">;
  form: UseFormReturn<LogFilters>;
};

const protoFilters = [
  { value: "http", label: "HTTP" },
  { value: "sse", label: "SSE" },
  { value: "websocket", label: "WebSocket" },
  { value: "grpc", label: "gRPC" },
];

export default function Header({ table, form }: HeaderProps) {
  return (
    <HookForm form={form}>
      <div className="flex items-center gap-2">
        <div className="relative min-w-52 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <table.Subscribe selector={({ globalFilter }) => globalFilter}>
            {(value) => (
              <Input
                value={typeof value === "string" ? value : ""}
                onChange={({ target }) => table.setGlobalFilter(target.value)}
                placeholder="Search path, method or status…"
                aria-label="Search request logs"
                className="h-8 rounded-lg pl-9"
              />
            )}
          </table.Subscribe>
        </div>
        <DateTimeRangeField name="dateTimeRange" className="h-8 rounded-lg" align="end" />
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <MultiSelectField
          name="method"
          options={["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"]}
          placeholder="All methods"
          className="min-h-8 w-40 rounded-lg"
        />
        <MultiSelectField name="status" options={statusFilters} placeholder="All statuses" className="min-h-8 w-52 rounded-lg" />
        <MultiSelectField name="proto" options={protoFilters} placeholder="All protocols" className="min-h-8 w-40 rounded-lg" />
      </div>
    </HookForm>
  );
}
