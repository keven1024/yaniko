import { useState } from "react";
import { useTranslation } from "react-i18next";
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
import { useAppLogList, useAppPrefixList } from "@/hooks/use-app";
import { useForm, useWatch } from "react-hook-form";
import type { DateTimeRange } from "@/components/date-time-range-picker";
import HookForm from "@/components/field/hook-form";
import Header from "./header";
import Footer from "./footer";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { cn } from "@/lib/utils";
import LogDetail, { Outcome, StatusPill, type RequestLog } from "@/components/log/detail";
import { ArrowDown, ArrowUp, ChevronsUpDown, Inbox } from "lucide-react";

type LogForm = {
  search: string;
  source: string[];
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

function useColumns() {
  const { t } = useTranslation();
  return helper.columns([
    helper.accessor("created_at", {
      header: t("log.columns.time"),
      cell: ({ getValue }) => (
        <span className="font-mono text-xs tabular-nums text-muted-foreground" title={dayjs(getValue()).format("YYYY-MM-DD HH:mm:ss.SSS")}>
          {dayjs(getValue()).format("HH:mm:ss.SSS")}
        </span>
      ),
    }),
    helper.accessor("method", {
      header: t("log.columns.method"),
      cell: ({ getValue }) => <span className="font-mono text-xs font-semibold">{getValue()}</span>,
    }),
    helper.accessor("status", {
      header: t("log.columns.status"),
      cell: ({ getValue }) => <StatusPill status={getValue()} />,
    }),
    helper.accessor("protocol", {
      header: t("log.columns.protocol"),
      cell: ({ getValue }) => <span className="block text-xs uppercase text-muted-foreground">{getValue()}</span>,
    }),
    helper.accessor("duration", {
      header: t("log.columns.duration"),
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
      header: () => <span className="w-full text-center">{t("log.columns.outcome")}</span>,
      enableSorting: false,
      cell: ({ getValue }) => <Outcome value={getValue()} iconOnly />,
    }),
    helper.accessor("path", {
      header: t("log.columns.path"),
      enableSorting: false,
      cell: ({ getValue }) => (
        <span className="block max-w-[32rem] truncate font-mono text-xs" title={getValue()}>
          {getValue()}
        </span>
      ),
    }),
    helper.accessor("ip", {
      header: t("log.columns.ip"),
      enableSorting: false,
      cell: ({ getValue }) => <span className="block font-mono text-xs text-muted-foreground">{getValue()}</span>,
    }),
  ]);
}

export type LogTable = ReactTable<typeof features, RequestLog>;

export default function Log() {
  const columns = useColumns();
  const [selected, setSelected] = useState<string | null>(null);
  const [sorting, setSorting] = useState<SortingState>([{ id: "created_at", desc: true }]);
  const [now] = useState(() => dayjs().startOf("minute"));
  const form = useForm<LogForm>({
    defaultValues: {
      search: "",
      source: [],
      method: [],
      status: [],
      proto: [],
      dateTimeRange: { from: now.subtract(1, "hour").toDate(), to: now.toDate() },
      pageSize: "20",
    },
  });
  const [search, source, method, status, proto, { from, to }, size] = useWatch({
    control: form.control,
    name: ["search", "source", "method", "status", "proto", "dateTimeRange", "pageSize"],
  });
  const params = new URLSearchParams();
  if (search) params.set("search", search);
  method.forEach((value) => params.append("method", value));
  status.forEach((value) => params.append("status", value));
  proto.forEach((value) => params.append("protocol", value));
  if (from) params.set("start_time", String(from.getTime()));
  if (to) params.set("end_time", String(to.getTime() + 59_999));
  const filtered = params.size > 0 || source.length > 0;
  params.set("sort", sorting[0].id);
  params.set("desc", String(sorting[0].desc));

  const prefixes = useAppPrefixList();
  const sources = ["session", ...(prefixes.data ?? []).map(({ prefix }) => prefix)];
  const logs = useAppLogList({
    filter: prefixes.data ? params : null,
    pageSize: Number(size || 20),
    source: source.length ? source : sources,
  });
  const result = { ...logs, isLoading: prefixes.isLoading || logs.isLoading, error: prefixes.error ?? logs.error };
  const { data = [], page, isLoading, error, pageIndex, pageSize } = result;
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
          <Header
            sources={sources}
            mutate={async () => {
              await prefixes.mutate();
              await logs.mutate();
            }}
          />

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
                    <TableRow key={row.id} onClick={() => setSelected(row.id)} className="cursor-pointer">
                      {row.getAllCells().map((cell) => (
                        <TableCell key={cell.id} className="px-3 py-2">
                          <table.FlexRender cell={cell} />
                        </TableCell>
                      ))}
                    </TableRow>
                  ))
                ) : (
                  <Empty isLoading={isLoading} error={error} filtered={filtered} colSpan={columns.length} />
                )}
              </TableBody>
            </Table>
          </div>

          <Footer table={table} result={result} />
        </div>
      </HookForm>

      <LogDetail id={selected} onOpenChange={(open) => !open && setSelected(null)} />
    </main>
  );
}

function Empty({ isLoading, error, filtered, colSpan }: { isLoading: boolean; error?: Error; filtered: boolean; colSpan: number }) {
  const { t } = useTranslation();
  return (
    <TableRow className="hover:bg-transparent">
      <TableCell colSpan={colSpan} className="h-48">
        <div className="flex flex-col items-center justify-center gap-2 text-center">
          <span className="flex size-10 items-center justify-center rounded-xl bg-muted text-muted-foreground">
            <Inbox className="size-5" />
          </span>
          <p className="text-sm font-medium">
            {isLoading ? t("log.empty.loading") : error ? t("log.empty.error") : !filtered ? t("log.empty.noRequests") : t("log.empty.noMatch")}
          </p>
          <p className="max-w-sm text-xs text-muted-foreground">
            {error?.message ?? (isLoading ? null : !filtered ? t("log.empty.noRequestsHint") : t("log.empty.noMatchHint"))}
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
