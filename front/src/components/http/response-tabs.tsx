import { useState, type ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Logs, LogsHeader } from "./logs";
import { Response, ResponseHeader } from "./response";

type ResponseTabsProps = ComponentProps<typeof Logs> &
  Pick<ComponentProps<typeof LogsHeader>, "onRefresh"> &
  Pick<ComponentProps<typeof Response>, "result">;

export default function ResponseTabs({ result, onRefresh, ...logs }: ResponseTabsProps) {
  const { t } = useTranslation();
  const [tab, setTab] = useState("response");
  const [view, setView] = useState("Body");

  return (
    <Tabs value={tab} onValueChange={setTab} className="min-w-0 gap-0 lg:min-h-0">
      <header className="flex min-h-10 shrink-0 flex-wrap items-center gap-2 border-b px-3 py-1">
        <TabsList className="mr-auto">
          <TabsTrigger value="response">{t("client.response.tabs.response")}</TabsTrigger>
          <TabsTrigger value="logs">{t("client.response.tabs.logs")}</TabsTrigger>
        </TabsList>
        {tab === "response" ? (
          <ResponseHeader result={result} value={view} onChange={setView} />
        ) : (
          <LogsHeader count={logs.data.length} isLoading={logs.isLoading} onRefresh={onRefresh} />
        )}
      </header>
      <TabsContent value="response" className="min-h-0 overflow-auto">
        <Response result={result} view={view} />
      </TabsContent>
      <TabsContent value="logs" className="flex min-h-0 flex-col">
        <Logs {...logs} />
      </TabsContent>
    </Tabs>
  );
}
