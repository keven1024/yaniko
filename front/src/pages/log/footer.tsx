import type { Table } from "@tanstack/react-table";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { SelectValue } from "@/components/ui/select";
import { Button } from "@/components/ui/button";
import { SelectField } from "@/components/field";
import type { features } from "./columns";
import type { RequestLog } from "./types";
import type { useLogLists } from "./use-log-page";

const pageSizeItems = ["10", "20", "50", "100"].map((size) => ({ value: size, label: `${size} / page` }));

type FooterProps = {
  table: Table<typeof features, RequestLog>;
  page: ReturnType<typeof useLogLists>;
};

export default function Footer({ table, page }: FooterProps) {
  const { rowCount, offset, pageIndex, setPage, isLoading, error } = page;

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 px-1 text-xs text-muted-foreground">
      <div className="font-mono tabular-nums">
        {rowCount === 0 ? "0 requests" : `${offset + 1}–${offset + table.getRowModel().rows.length} of ${rowCount} requests`}
      </div>
      <div className="flex items-center gap-1.5">
        <SelectField name="pageSize" options={pageSizeItems} className="h-7! w-28! rounded-lg text-xs" aria-label="Rows per page">
          {({ value }) => <SelectValue>{value} / page</SelectValue>}
        </SelectField>
        <Button
          variant="outline"
          size="icon-sm"
          onClick={() => setPage(pageIndex - 1)}
          disabled={!table.getCanPreviousPage()}
          aria-label="Previous page"
        >
          <ChevronLeft />
        </Button>
        <span className="min-w-14 text-center font-mono tabular-nums">
          {pageIndex + 1} / {isLoading || error ? "…" : Math.max(table.getPageCount(), 1)}
        </span>
        <Button variant="outline" size="icon-sm" onClick={() => setPage(pageIndex + 1)} disabled={!table.getCanNextPage()} aria-label="Next page">
          <ChevronRight />
        </Button>
      </div>
    </div>
  );
}
