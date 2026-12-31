import { ChevronLeft, ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { SelectValue } from "@/components/ui/select";
import { Button } from "@/components/ui/button";
import { SelectField } from "@/components/field";
import type { LogTable } from "./index";
import type { useAppLogList } from "@/hooks/use-app";

function usePageSizeItems() {
  const { t } = useTranslation();
  return ["10", "20", "50", "100"].map((size) => ({ value: size, label: t("log.footer.pageSizeOption", { size }) }));
}

type FooterProps = {
  table: LogTable;
  result: ReturnType<typeof useAppLogList>;
};

export default function Footer({ table, result }: FooterProps) {
  const { t } = useTranslation();
  const pageSizeItems = usePageSizeItems();
  const { page, pageIndex, setPage, isLoading, error } = result;
  const { total = 0, offset = 0 } = page ?? {};

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 px-1 text-xs text-muted-foreground">
      <div className="font-mono tabular-nums">
        {total === 0
          ? t("log.footer.zero")
          : t("log.footer.range", { count: total, start: offset + 1, end: offset + table.getRowModel().rows.length })}
      </div>
      <div className="flex items-center gap-1.5">
        <SelectField name="pageSize" options={pageSizeItems} className="h-7! w-28! rounded-lg text-xs">
          {({ value }) => <SelectValue>{t("log.footer.pageSizeOption", { size: value })}</SelectValue>}
        </SelectField>
        <Button variant="outline" size="icon-sm" onClick={() => setPage(pageIndex - 1)} disabled={!table.getCanPreviousPage()}>
          <ChevronLeft />
        </Button>
        <span className="min-w-14 text-center font-mono tabular-nums">
          {pageIndex + 1} / {isLoading || error ? "…" : Math.max(table.getPageCount(), 1)}
        </span>
        <Button variant="outline" size="icon-sm" onClick={() => setPage(pageIndex + 1)} disabled={!table.getCanNextPage()}>
          <ChevronRight />
        </Button>
      </div>
    </div>
  );
}
