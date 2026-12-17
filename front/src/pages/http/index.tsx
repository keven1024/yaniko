import { useEffect, useState } from "react";
import { useForm, useFormContext } from "react-hook-form";
import { useSearchParams } from "react-router";
import { useLogLists } from "../log/use-log-page";
import { Send, Square } from "lucide-react";
import { Button } from "@/components/ui/button";
import { InputField, SelectField } from "@/components/field";
import HookForm from "@/components/field/hook-form";
import { requestInit, type HttpFormValues } from "./request-init";
import RequestTabs from "./request-tabs";
import Response from "./response";
import { toast } from "@/components/ui/toast";
import { encodeUrl } from "@/utils/url";

const defaultUrl = "http://localhost:5100//c:201/h:content-type:application-json/test/h:x-key:value/b:hello/b:{'a'\\:1}/d:1?a=1&b=2";

const methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"].map((value) => ({ value, label: value }));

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
  const { data = [], mutate, error, isLoading } = useLogLists(`start_time=${start}`, 100);

  return (
    <HookForm form={form}>
      <main className="flex h-svh min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-background">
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
            <Response data={data} error={error} isLoading={isLoading} onRefresh={() => mutate()} />
          </section>
        </div>
      </main>
    </HookForm>
  );
}

type RequestHeaderProps = {
  onSend: (values: HttpFormValues, signal: AbortSignal) => Promise<void>;
  onComplete?: () => void;
};

export function RequestHeader({ onSend, onComplete }: RequestHeaderProps) {
  const { handleSubmit } = useFormContext<HttpFormValues>();
  const [controller, setController] = useState<AbortController | null>(null);

  const send = handleSubmit(async (values) => {
    const request = new AbortController();
    setController(request);
    try {
      await onSend(values, request.signal);
    } catch (error) {
      if (request.signal.aborted) return;
      toast.add({
        title: "Request failed",
        description: error instanceof Error ? error.message : "The request could not be sent.",
        type: "error",
      });
    } finally {
      setController(null);
      onComplete?.();
    }
  });

  return (
    <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
      <SelectField name="method" defaultValue="GET" options={methods} className="h-9! w-26! shrink-0 rounded-lg font-mono text-xs font-medium" />
      <div className="min-w-0 flex-1">
        <InputField name="url" className="h-9 rounded-lg font-mono text-xs" />
      </div>
      <Button
        type="button"
        size="lg"
        variant={controller ? "secondary" : "default"}
        onClick={controller ? () => controller.abort() : send}
        className={`w-25 rounded-lg ${controller ? "" : "bg-foreground text-background hover:bg-foreground/85"}`}
      >
        {controller ? <Square /> : <Send />}
        {controller ? "Cancel" : "Send"}
      </Button>
    </header>
  );
}
