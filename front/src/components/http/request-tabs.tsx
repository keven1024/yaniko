import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import { useFormContext, useWatch } from "react-hook-form";
import { CommandView } from "@/components/command-view";
import { KeyValueField } from "@/components/field";
import { KeyValueEditor } from "@/components/key-value-editor";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { splitUnescaped } from "@/utils/command";
import { useCmdOptions } from "./command-options";
import Message from "./message";
import RequestBody from "./request-body";
import type { HttpFormValues } from "./fetch-config";
import { useRequestParams } from "./use-request-params";

function tabIndicator(content: boolean | number, hasContentLabel: string) {
  if (content === true) {
    return (
      <span className="size-1.5 rounded-full bg-green-500">
        <span className="sr-only">{hasContentLabel}</span>
      </span>
    );
  }
  return typeof content === "number" && content > 0 ? <span className="text-xs tabular-nums optional:75">{content}</span> : null;
}

export default function RequestTabs({ onSendMessage }: { onSendMessage?: ComponentProps<typeof Message>["onSend"] }) {
  const { t } = useTranslation();
  const cmdOptions = useCmdOptions();
  const commandPrefixes = new Set(cmdOptions.flatMap(({ prefix }) => prefix));
  const { control } = useFormContext<HttpFormValues>();
  const [method = "Get", headers, body, message] = useWatch({ control, name: ["method", "headers", "body", "message"] });
  const { path, params, updatePath, updateParams } = useRequestParams();
  const tabs = [
    {
      key: "command",
      label: t("client.request.tabs.commands"),
      getContentIndicator: () => splitUnescaped(path, "/").filter((part) => commandPrefixes.has(splitUnescaped(part, ":")[0])).length,
      com: <CommandView value={path} options={cmdOptions} onChange={updatePath} />,
    },
    {
      key: "params",
      label: t("client.request.tabs.params"),
      getContentIndicator: () => params.filter(({ active, key, value }) => active !== false && (key?.trim() || value?.trim())).length,
      com: <KeyValueEditor value={params} onChange={updateParams} placeholder={"page: 1\nlimit: 20"} />,
    },
    {
      key: "header",
      label: t("client.request.tabs.headers"),
      disabled: method === "WebSocket",
      getContentIndicator: () => headers?.filter(({ active, key }) => active !== false && key?.trim()).length ?? 0,
      com: <KeyValueField name="headers" placeholder={"Accept: application/json\nX-Request-Id: demo"} />,
    },
    {
      key: "body",
      label: t("client.request.tabs.body"),
      disabled: ["Get", "Head", "WebSocket"].includes(method),
      getContentIndicator: () => (body?.type ?? "none") !== "none",
      com: <RequestBody />,
    },
    {
      key: "message",
      label: t("client.request.tabs.message"),
      disabled: method !== "WebSocket",
      getContentIndicator: () => !!message,
      com: <Message onSend={onSendMessage} />,
    },
  ];

  return (
    <Tabs defaultValue="command" className="gap-0">
      <TabsList className="w-full shrink-0 justify-start gap-1 overflow-x-auto rounded-none border-b bg-transparent px-3 group-data-horizontal/tabs:h-10">
        {tabs.map(({ key, label, disabled, getContentIndicator }) => (
          <TabsTrigger
            key={key}
            value={key}
            disabled={disabled}
            className="h-7 flex-none px-2.5 text-xs text-muted-foreground data-active:bg-secondary! data-active:text-secondary-foreground! data-active:hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)]!"
          >
            {label}
            {tabIndicator(getContentIndicator(), t("client.request.tabs.hasContent"))}
          </TabsTrigger>
        ))}
      </TabsList>

      {tabs.map(({ key, com }) => (
        <TabsContent key={key} value={key} className="p-4">
          {com}
        </TabsContent>
      ))}
    </Tabs>
  );
}
