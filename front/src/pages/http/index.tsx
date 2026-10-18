import { useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { Send } from "lucide-react";
import FormButton from "@/components/field/form-button";
import { InputField, SelectField } from "@/components/field";
import HookForm from "@/components/field/hook-form";
import RequestTabs from "./request-tabs";
import Response, { type HttpResponse } from "./response";

type HttpFormValues = {
  method: string;
  url: string;
  headers: Record<string, string>;
  body: {
    active: 'formdata' | 'binary' | 'urlencoded' | 'raw';
    formdata: FormData;
    binary: Blob;
    urlencoded: string;
    raw: string;
  };
};

const defaultUrl = "http://localhost:5100//c:201/h:content-type:application-json/test/h:x-key:value/b:hello/d:1";

export default function Http() {
  const form = useForm<HttpFormValues>();
  const { setValue, watch } = form;
  const { method, url } = watch();
  const [response, setResponse] = useState<HttpResponse | null>(null);

  const parsedUrl = useMemo(() => {
    try {
      return new URL(url || defaultUrl);
    } catch {
      return new URL(defaultUrl);
    }
  }, [url]);

  async function sendRequest(values: HttpFormValues) {
    let requestUrl: URL;
    try {
      requestUrl = new URL(values.url || defaultUrl);
    } catch {
      setResponse({
        status: 0,
        statusText: "",
        url: values.url || "",
        duration: 0,
        headers: [],
        body: "",
        error: "Invalid request URL.",
      });
      return;
    }

    const requestMethod = values.method || "GET";
    const startedAt = performance.now();
    try {
      const result = await fetch(requestUrl, {
        method: requestMethod,
        headers: values.headers,
      });
      const body = await result.text();
      setResponse({
        status: result.status,
        statusText: result.statusText,
        url: requestUrl.toString(),
        duration: performance.now() - startedAt,
        headers: Array.from(result.headers.entries()),
        body,
      });
    } catch (error) {
      setResponse({
        status: 0,
        statusText: "",
        url: requestUrl.toString(),
        duration: performance.now() - startedAt,
        headers: [],
        body: "",
        error: error instanceof Error ? error.message : "Request failed.",
      });
    }
  }

  return (
    <HookForm form={form}>
      <main className="min-w-0 flex-1 overflow-y-auto bg-muted/20">
        <div className="mx-auto w-full p-5 md:p-8">
          <header className="mb-6">
            <p className="text-xs font-semibold uppercase tracking-[0.16em] text-primary">Request builder</p>
            <h1 className="mt-2 text-2xl font-semibold tracking-tight">HTTP workbench</h1>
            <p className="mt-1 text-sm text-muted-foreground">Configure a request and inspect its response.</p>
          </header>

          <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1.05fr)_minmax(380px,0.95fr)]">
            <section className="min-w-0 rounded-2xl border bg-background p-5 shadow-sm md:p-6">
              <div className="flex flex-col gap-3 sm:flex-row">
                <div className="sm:w-32">
                  <SelectField name="method" label="Method" defaultValue="GET" options={["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"].map((value) => ({ value, label: value }))} className="h-9 rounded-xl" />
                </div>
                <div className="min-w-0 flex-1">
                  <InputField name="url" defaultValue={defaultUrl} label="Request URL" className="h-9 rounded-xl font-mono text-xs" />
                </div>
                <div className="sm:self-end">
                  <FormButton
                    type="button"
                    onClick={async () => {
                      await form.handleSubmit(sendRequest)();
                    }}
                    className="h-9 w-full sm:w-auto"
                  >
                    <Send />Send
                  </FormButton>
                </div>
              </div>

              <RequestTabs
                parsedUrl={parsedUrl}
                url={url}
                onUrlChange={(nextUrl) => setValue("url", nextUrl, { shouldDirty: true })}
              />

            </section>

            <Response method={method} response={response} />
          </div>
        </div>
      </main>
    </HookForm>
  );
}
