import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { useSearchParams } from "react-router";
import { useInterval } from "react-use";
import { useAppConfig, useAppLogList } from "@/hooks/use-app";
import HookForm from "@/components/field/hook-form";
import { requestInit, type HttpFormValues } from "@/components/http/request-init";
import RequestHeader from "@/components/http/request-header";
import RequestTabs from "@/components/http/request-tabs";
import RequestLogList from "@/components/http/request-log-list";
import { encodeUrl } from "@/utils/url";

export default function Http() {
  const [searchParams] = useSearchParams();
  const { data: config } = useAppConfig();
  const url = searchParams.get("url") || (config?.url ? `${config.url.replace(/\/+$/, "")}/get` : "");
  const form = useForm<HttpFormValues>({
    defaultValues: { url },
    shouldUnregister: false,
  });
  const { resetField } = form || {};
  useEffect(() => {
    resetField("url", { defaultValue: url });
  }, [resetField, url]);

  const [start] = useState(Date.now);
  const {
    data = [],
    mutate,
    error,
    isLoading,
  } = useAppLogList({
    filter: new URLSearchParams({ start_time: String(start) }),
    pageSize: 100,
  });
  const [refreshUntil, setRefreshUntil] = useState(0);
  useInterval(
    () => {
      void mutate();
      if (Date.now() >= refreshUntil) setRefreshUntil(0);
    },
    refreshUntil ? 1000 : null,
  );

  return (
    <HookForm form={form}>
      <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-background md:h-svh">
        <RequestHeader
          onSend={async (values, signal) => {
            const response = await fetch(encodeUrl(values.url), { ...requestInit(values), signal });
            await response.body?.pipeTo(new WritableStream());
          }}
          onComplete={() => {
            void mutate();
            setRefreshUntil(Date.now() + 5000);
          }}
        />

        <div className="grid min-h-0 flex-1 grid-cols-1 overflow-y-auto lg:grid-cols-2 lg:overflow-hidden">
          <section className="min-w-0 lg:min-h-0 lg:overflow-y-auto lg:border-r">
            <RequestTabs />
          </section>
          <section className="min-w-0 lg:min-h-0 lg:overflow-y-auto">
            <RequestLogList data={data} error={error} isLoading={isLoading} onRefresh={() => mutate()} />
          </section>
        </div>
      </main>
    </HookForm>
  );
}
