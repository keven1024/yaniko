import { useState } from "react";
import { useForm } from "react-hook-form";
import dayjs from "dayjs";
import { Send } from "lucide-react";
import FormButton from "@/components/field/form-button";
import { InputField, SelectField } from "@/components/field";
import HookForm from "@/components/field/hook-form";
import RequestTabs from "./request-tabs";
import Response, { type HttpResponse } from "./response";
import { toast } from "@/components/ui/toast";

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
  const [data, setData] = useState<HttpResponse[]>([]);

  async function sendRequest(values: HttpFormValues) {
    const { url, method, headers } = values || {};

    const startedAt = performance.now();
    try {
      const response = await fetch(url, { method, headers, });
      const body = await response.text();
      setData((s) => [...s, {
        response,
        duration: performance.now() - startedAt,
        time: dayjs().format("YYYY-MM-DD HH:mm:ss"),
        body,
      }]);
    } catch (error) {
      toast.add({
        title: "Request failed",
        description: error instanceof Error ? error.message : "The request could not be sent.",
        type: "error",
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
              <RequestTabs />
            </section>
            <Response data={data} />
          </div>
        </div>
      </main>
    </HookForm>
  );
}
