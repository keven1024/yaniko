import { RefreshCw, Search } from "lucide-react";
import { useTranslation } from "react-i18next";
import { DateTimeRangeField, InputField, MultiSelectField } from "@/components/field";
import AsyncButton from "@/components/async-button";
import { useStatusFilters } from "./status-filters";

const protoFilters = [
  { value: "http", label: "HTTP" },
  { value: "sse", label: "SSE" },
  { value: "websocket", label: "WebSocket" },
  { value: "grpc", label: "gRPC" },
];

export default function Header({ sources, mutate }: { sources: string[]; mutate: () => Promise<unknown> }) {
  const { t } = useTranslation();
  const statusFilters = useStatusFilters();
  return (
    <>
      <div className="flex items-center gap-2">
        <div className="relative min-w-52 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <InputField name="search" placeholder={t("log.header.searchPlaceholder")} className="h-8 rounded-lg pl-9" />
        </div>
        <DateTimeRangeField name="dateTimeRange" className="h-8 rounded-lg" align="end" />
        <AsyncButton
          type="button"
          variant="outline"
          size="icon"
          className="size-8 rounded-lg"
          title={t("log.header.refresh")}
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
          options={sources.map((value) => ({ value, label: value === "session" ? t("log.header.currentSession") : `/${value}` }))}
          placeholder={t("log.header.allSources")}
          className="min-h-8 w-52 rounded-lg"
        />
        <MultiSelectField
          name="method"
          options={["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"]}
          placeholder={t("log.header.allMethods")}
          className="min-h-8 w-40 rounded-lg"
        />
        <MultiSelectField name="status" options={statusFilters} placeholder={t("log.header.allStatuses")} className="min-h-8 w-52 rounded-lg" />
        <MultiSelectField name="proto" options={protoFilters} placeholder={t("log.header.allProtocols")} className="min-h-8 w-40 rounded-lg" />
      </div>
    </>
  );
}
