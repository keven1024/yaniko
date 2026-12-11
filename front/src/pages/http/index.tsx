import { useState } from "react";
import { useForm } from "react-hook-form";
import dayjs from "dayjs";
import { Send } from "lucide-react";
import FormButton from "@/components/field/form-button";
import { InputField, SelectField } from "@/components/field";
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

const methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"].map((value) => ({ value, label: value }));

export default function Http() {
  const form = useForm<HttpFormValues>({
    shouldUnregister: false,
  });
  const [data, setData] = useState<HttpResponse[]>([]);

  async function send() {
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
  }

  return (
    <HookForm form={form}>
      <main className="flex h-svh min-w-0 flex-1 flex-col overflow-hidden bg-background">
        <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
          <SelectField
            name="method"
            defaultValue="GET"
            options={methods}
            className="w-[104px] shrink-0"
            triggerClassName="rounded-lg font-mono text-xs font-medium"
          />
          <div className="min-w-0 flex-1">
            <InputField
              name="url"
              defaultValue={defaultUrl}
              placeholder="http://localhost:5100/c:200/b:hello"
              className="h-9 rounded-lg font-mono text-xs"
            />
          </div>
          <FormButton
            type="button"
            size="lg"
            disabled={false}
            onClick={send}
            className="shrink-0 rounded-lg bg-foreground px-4 text-background hover:bg-foreground/85"
          >
            <Send />Send
          </FormButton>
        </header>

        <div className="grid min-h-0 flex-1 grid-cols-1 overflow-y-auto lg:grid-cols-2 lg:overflow-hidden">
          <section className="min-w-0 lg:min-h-0 lg:overflow-y-auto lg:border-r">
            <RequestTabs />
          </section>
          <section className="min-w-0 lg:min-h-0 lg:overflow-y-auto">
            <Response data={data} />
          </section>
        </div>
      </main>
    </HookForm>
  );
}
