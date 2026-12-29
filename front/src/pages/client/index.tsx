import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { useSearchParams } from "react-router";
import { useAppConfig } from "@/hooks/use-app";
import HookForm from "@/components/field/hook-form";
import type { HttpFormValues } from "@/components/http/fetch-config";
import RequestHeader from "@/components/http/request-header";
import RequestTabs from "@/components/http/request-tabs";
import ResponseTabs from "@/components/http/response-tabs";
import { useRequest } from "@/components/http/use-request";
import { useRequestLogs } from "@/components/http/use-request-logs";

export default function ApiClient() {
  const [searchParams] = useSearchParams();
  const { data: config } = useAppConfig();
  const url = searchParams.get("url") || (config?.url ? `${config.url.replace(/\/+$/, "")}/get` : "");
  const form = useForm<HttpFormValues>({
    defaultValues: { url, method: /^wss?:/i.test(url) ? "WebSocket" : "Get" },
    shouldUnregister: false,
  });
  const { resetField } = form;
  useEffect(() => {
    resetField("url", { defaultValue: url });
  }, [resetField, url]);

  const { result, send, sendMessage } = useRequest();
  const { onComplete, ...props } = useRequestLogs();

  return (
    <HookForm form={form}>
      <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-background md:h-svh">
        <RequestHeader onSend={send} onComplete={onComplete} />

        <div className="grid min-h-0 flex-1 grid-cols-1 overflow-y-auto lg:grid-cols-2 lg:overflow-hidden">
          <section className="min-w-0 lg:min-h-0 lg:overflow-y-auto lg:border-r">
            <RequestTabs onSendMessage={sendMessage} />
          </section>
          <ResponseTabs result={result} {...props} />
        </div>
      </main>
    </HookForm>
  );
}
