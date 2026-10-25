import { useState } from "react";
import { useForm } from "react-hook-form";
import dayjs from "dayjs";
import { Send } from "lucide-react";
import FormButton from "@/components/field/form-button";
import { SelectField, TextareaField } from "@/components/field";
import HookForm from "@/components/field/hook-form";
import type { KeyValueItem } from "@/components/key-value-editor";
import RequestTabs from "./request-tabs";
import Response, { type HttpResponse } from "./response";
import { toast } from "@/components/ui/toast";
import { encodeUrl } from "@/utils/url";

type HttpFormValues = {
  method: string;
  url: string;
  headers: KeyValueItem[];
  body: {
    active: 'formdata' | 'binary' | 'urlencoded' | 'raw';
    formdata: FormData;
    binary: Blob;
    urlencoded: string;
    raw: string;
  };
};

const defaultUrl = "http://localhost:5100//c:201/h:content-type:application-json/test/h:x-key:value/b:hello/b:{'a'\\:1}/d:1?a=1&b=2";

export default function Http() {
  const form = useForm<HttpFormValues>({
    shouldUnregister: false,
  });
  const [data, setData] = useState<HttpResponse[]>([]);

  return (
    <HookForm form={form}>
      <main className="min-w-0 flex-1 overflow-y-auto bg-muted/20">
        <div className="mx-auto w-full p-5 md:p-8">
          <header className="mb-6">
            <p className="text-xs font-semibold uppercase tracking-[0.16em] text-primary">Request builder</p>
            <h1 className="mt-2 text-2xl font-semibold tracking-tight">HTTP workbench</h1>
            <p className="mt-1 text-sm text-muted-foreground">Configure a request and inspect its response.</p>
          </header>

          <div className="grid min-w-0 gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] lg:items-start">
            <section className="min-w-0 rounded-2xl border bg-background p-5 shadow-sm md:p-6 flex-1">
              <div className="flex min-w-0 flex-row gap-2">
                <div className="min-w-0 flex-1">
                  <TextareaField name="url" defaultValue={defaultUrl} label="Request URL" wrap="soft" className="h-9 min-w-0 max-w-full break-all overflow-y-auto rounded-xl font-mono text-xs" />
                </div>
                <div className="flex flex-col gap-3 justify-between">
                  <SelectField name="method" label="Method" defaultValue="GET" options={["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"].map((value) => ({ value, label: value }))} className="h-9 rounded-xl" />
                  <FormButton
                    type="button"
                    onClick={async () => {
                      await form.handleSubmit(async (values: HttpFormValues) => {
                        const { url, method, headers } = values || {};

                        const startedAt = performance.now();
                        try {
                          const response = await fetch(encodeUrl(url), {
                            method, headers: headers
                              ?.filter((item): item is KeyValueItem & { key: string } =>
                                item.active !== false && typeof item.key === "string" && item.key !== ""
                              )
                              .map(({ key, value }) => [key, value ?? ""]),
                          });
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
                      })();
                    }}
                    className="w-full"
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
