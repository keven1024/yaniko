import { useState } from "react";
import dayjs from "dayjs";
import prettyMilliseconds from "pretty-ms";
import {
  createColumnHelper,
  rowPaginationFeature,
  rowSortingFeature,
  tableFeatures,
  useTable,
  type SortDirection,
  type SortingState,
  type Table as ReactTable,
} from "@tanstack/react-table";
import { useLogLists } from "./use-log-page";
import { useForm, useWatch } from "react-hook-form";
import type { DateTimeRange } from "@/components/date-time-range-picker";
import HookForm from "@/components/field/hook-form";
import Header from "./header";
import Footer from "./footer";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";
import LogDetail, { StatusPill } from "./detail";
import { ArrowDown, ArrowUp, ChevronsUpDown, CircleCheck, CircleSlash, CircleX, Inbox, Minus } from "lucide-react";
import type { RequestLog } from "./types";

type LogForm = {
  search: string;
  method: string[];
  status: string[];
  proto: string[];
  dateTimeRange: DateTimeRange;
  pageSize: string;
};

const features = tableFeatures({
  rowSortingFeature,
  rowPaginationFeature,
});

const helper = createColumnHelper<typeof features, RequestLog>();

const columns = helper.columns([
  helper.accessor("created_at", {
    header: "Time",
    cell: ({ getValue }) => (
      <span className="font-mono text-xs tabular-nums text-muted-foreground" title={dayjs(getValue()).format("YYYY-MM-DD HH:mm:ss.SSS")}>
        {dayjs(getValue()).format("HH:mm:ss.SSS")}
      </span>
    ),
  }),
  helper.accessor("method", {
    header: "Method",
    cell: ({ getValue }) => <span className="font-mono text-xs font-semibold">{getValue()}</span>,
  }),
  helper.accessor("status", {
    header: "Status",
    cell: ({ getValue }) => <StatusPill status={getValue()} />,
  }),
  helper.accessor("protocol", {
    header: "Protocol",
    cell: ({ getValue }) => <span className="block text-xs uppercase text-muted-foreground">{getValue()}</span>,
  }),
  helper.accessor("duration", {
    header: "Duration",
    enableSorting: false,
    cell: ({ getValue }) => {
      const duration = getValue();
      return (
        <span className="font-mono text-xs tabular-nums">
          {duration == null ? "—" : prettyMilliseconds(duration, { millisecondsDecimalDigits: 2, unitCount: 1 })}
        </span>
      );
    },
  }),
  helper.accessor("outcome", {
    header: () => <span className="w-full text-center">Outcome</span>,
    enableSorting: false,
    cell: ({ getValue }) => {
      const {
        icon: Icon,
        label,
        color,
      } = {
        completed: { icon: CircleCheck, label: "Completed", color: "text-emerald-600 dark:text-emerald-400" },
        aborted: { icon: CircleSlash, label: "Aborted", color: "text-amber-600 dark:text-amber-400" },
        failed: { icon: CircleX, label: "Failed", color: "text-amber-600 dark:text-amber-400" },
        unknown: { icon: Minus, label: "No outcome recorded", color: "text-muted-foreground" },
      }[getValue() ?? "unknown"];

      return (
        <Tooltip>
          <TooltipTrigger render={<span role="img" tabIndex={0} />} aria-label={label} className="mx-auto block w-fit">
            <Icon className={cn("size-4", color)} />
          </TooltipTrigger>
          <TooltipContent>{label}</TooltipContent>
        </Tooltip>
      );
    },
  }),
  helper.accessor("path", {
    header: "Path",
    enableSorting: false,
    cell: ({ getValue }) => (
      <span className="block max-w-[32rem] truncate font-mono text-xs" title={getValue()}>
        {getValue()}
      </span>
    ),
  }),
  helper.accessor("ip", {
    header: "IP",
    enableSorting: false,
    cell: ({ getValue }) => <span className="block font-mono text-xs text-muted-foreground">{getValue()}</span>,
  }),
]);

export type LogTable = ReactTable<typeof features, RequestLog>;

export default function Log() {
  const [selected, setSelected] = useState<RequestLog | null>(null);
  const [sorting, setSorting] = useState<SortingState>([{ id: "created_at", desc: true }]);
  const [now] = useState(() => dayjs().startOf("minute"));
  const form = useForm<LogForm>({
    defaultValues: {
      search: "",
      method: [],
      status: [],
      proto: [],
      dateTimeRange: { from: now.subtract(1, "hour").toDate(), to: now.toDate() },
      pageSize: "20",
    },
  });
  const [search, method, status, proto, { from, to }, size] = useWatch({
    control: form.control,
    name: ["search", "method", "status", "proto", "dateTimeRange", "pageSize"],
  });
  const params = new URLSearchParams();
  if (search) params.set("search", search);
  method.forEach((value) => params.append("method", value));
  status.forEach((value) => params.append("status", value));
  proto.forEach((value) => params.append("protocol", value));
  if (from) params.set("start_time", String(from.getTime()));
  if (to) params.set("end_time", String(to.getTime() + 59_999));
  const filtered = params.size > 0;
  params.set("sort", sorting[0].id);
  params.set("desc", String(sorting[0].desc));

  const result = useLogLists(params.toString(), Number(size || 20));
  const { data = [], page, isLoading, error, pageIndex, pageSize, mutate } = result;
  const table = useTable({
    features,
    columns,
    data,
    getRowId: (row) => row.id,
    manualSorting: true,
    enableMultiSort: false,
    enableSortingRemoval: false,
    onSortingChange: setSorting,
    manualPagination: true,
    rowCount: page?.total ?? 0,
    state: { sorting, pagination: { pageIndex, pageSize } },
  });
  const rows = table.getRowModel().rows;

  return (
    <main className="flex min-w-0 flex-1 flex-col overflow-hidden bg-background">
      <HookForm form={form}>
        <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4 md:p-6">
          <Header mutate={mutate} />

          <div className="overflow-hidden rounded-xl border bg-background">
            <Table>
              <TableHeader>
                {table.getHeaderGroups().map((group) => (
                  <TableRow key={group.id} className="bg-muted/40 hover:bg-muted/40">
                    {group.headers.map((header) => (
                      <TableHead
                        key={header.id}
                        onClick={header.column.getToggleSortingHandler()}
                        className={cn("h-9 px-3 text-xs", header.column.getCanSort() && "cursor-pointer select-none")}
                      >
                        {header.isPlaceholder ? null : (
                          <span className="flex items-center gap-1.5">
                            <table.FlexRender header={header} />
                            {header.column.getCanSort() && <SortIcon direction={header.column.getIsSorted()} />}
                          </span>
                        )}
                      </TableHead>
                    ))}
                  </TableRow>
                ))}
              </TableHeader>
              <TableBody>
                {rows.length > 0 ? (
                  rows.map((row) => (
                    <TableRow key={row.id} onClick={() => setSelected(row.original)} className="cursor-pointer">
                      {row.getAllCells().map((cell) => (
                        <TableCell key={cell.id} className="px-3 py-2">
                          <table.FlexRender cell={cell} />
                        </TableCell>
                      ))}
                    </TableRow>
                  ))
                ) : (
                  <Empty isLoading={isLoading} error={error} filtered={filtered} />
                )}
              </TableBody>
            </Table>
          </div>

          <Footer table={table} result={result} />
        </div>
      </HookForm>

      <LogDetail entry={selected} onOpenChange={(open) => !open && setSelected(null)} />
    </main>
  );
}

function Empty({ isLoading, error, filtered }: { isLoading: boolean; error?: Error; filtered: boolean }) {
  return (
    <TableRow className="hover:bg-transparent">
      <TableCell colSpan={columns.length} className="h-48">
        <div className="flex flex-col items-center justify-center gap-2 text-center">
          <span className="flex size-10 items-center justify-center rounded-xl bg-muted text-muted-foreground">
            <Inbox className="size-5" />
          </span>
          <p className="text-sm font-medium">
            {isLoading
              ? "Loading request logs…"
              : error
                ? "Could not load request logs"
                : !filtered
                  ? "No requests recorded yet"
                  : "No requests match the filters"}
          </p>
          <p className="max-w-sm text-xs text-muted-foreground">
            {error?.message ??
              (isLoading
                ? null
                : !filtered
                  ? "Send a request from the HTTP workbench and it will show up here."
                  : "Adjust the search text or filters to see more results.")}
          </p>
        </div>
      </TableCell>
    </TableRow>
  );
}

export function SortIcon({ direction }: { direction: false | SortDirection }) {
  if (direction === "asc") return <ArrowUp className="size-3.5 text-foreground" />;
  if (direction === "desc") return <ArrowDown className="size-3.5 text-foreground" />;
  return <ChevronsUpDown className="size-3.5 text-muted-foreground/60" />;
}
