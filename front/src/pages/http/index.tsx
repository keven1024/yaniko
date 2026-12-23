import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { useSearchParams } from "react-router";
import { useAppLogList } from "@/hooks/use-app";
import HookForm from "@/components/field/hook-form";
import { requestInit, type HttpFormValues } from "@/components/http/request-init";
import RequestHeader from "@/components/http/request-header";
import RequestTabs from "@/components/http/request-tabs";
import RequestLogList from "@/components/http/request-log-list";
import { encodeUrl } from "@/utils/url";

const defaultUrl = "http://localhost:5100//c:201/h:content-type:application-json/test/h:x-key:value/b:hello/b:{'a'\\:1}/d:1?a=1&b=2";

export default function Http() {
  const [searchParams] = useSearchParams();
  const url = searchParams.get("url") || defaultUrl;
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

  return (
    <HookForm form={form}>
      <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-background md:h-svh">
        <RequestHeader
          onSend={async (values, signal) => {
            const response = await fetch(encodeUrl(values.url), { ...requestInit(values), signal });
            await response.body?.pipeTo(new WritableStream());
          }}
          onComplete={mutate}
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
