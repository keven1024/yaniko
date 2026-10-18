import { useForm } from "react-hook-form";
import { Send } from "lucide-react";
import { Button } from "@/components/ui/button";
import { CommandView, type CommandOptions } from "@/components/command-view";
import { InputField, MonacoField, SelectField, TextareaField } from "@/components/field";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import HookForm from "@/components/field/hook-form";
import { splitUnescaped } from "@/utils/command";

type HttpFormValues = {
  method: string;
  url: string;
  params: string;
  requestHeaders: string;
  requestBody: string;
  status: string;
  responseHeaders: string;
  responseBody: string;
  delay: string;
  encoding: string;
  stream: string;
};


const cmdOptions: CommandOptions[] = [
  {
    label: "status",
    prefix: ["c", "code"],
    Fields: [{
      com: InputField,
      key: "value",
      label: "Status code",
      rules: {
        required: "Status code is required",
        validate: (value) => {
          const status = Number(value);
          return Number.isInteger(status) && status >= 200 && status <= 599
            ? true
            : "Status code must be between 200 and 599";
        },
      },
    }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Set the response status code, for example c:201.",
  },
  {
    label: "header",
    prefix: ["h", "header"],
    Fields: [
      {
        com: InputField,
        key: "key",
        label: "Header name",
        placeholder: "Content-Type",
        rules: { required: "Header name is required" },
      },
      {
        com: InputField,
        key: "value",
        label: "Header value",
        placeholder: "application/json",
        rules: { required: "Header value is required" },
      },
    ],
    cmdToForm: (cmd) => {
      const [, key, ...value] = splitUnescaped(cmd, ":");
      return { key: key ?? "", value: value.join(":") };
    },
    formToCmd: (values, command) => `${command}:${values.key ?? ""}:${values.value ?? ""}`,
    desc: "Set a response header, for example h:Content-Type:application/json.",
  },
  {
    label: "body",
    prefix: ["b", "body"],
    Fields: [{ com: InputField, key: "value", label: "Body", placeholder: "{\"ok\":true}" }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Set the response body, for example b:{\"ok\":true}.",
  },
  {
    label: "delay",
    prefix: ["d", "delay"],
    Fields: [{ com: InputField, key: "value", label: "Delay", placeholder: "1 or 1:2:3" }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Supports d:1 for a fixed delay and d:1:2:3 for staged delays.",
  },
  {
    label: "encoding",
    prefix: ["e", "encoding"],
    Fields: [{
      com: SelectField,
      key: "value",
      label: "Encoding",
      options: ["gzip", "deflate", "br", "zstd", "identity", "none"].map((value) => ({ value, label: value })),
      rules: { required: "Encoding is required" },
    }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Set the response encoding, for example e:gzip.",
  },
  {
    label: "stream",
    prefix: ["stream"],
    desc: "Enable a streamed response.",
  },
  {
    label: "sse",
    prefix: ["sse"],
    desc: "Enable a Server-Sent Events response.",
  },
];


export default function Http() {
  const form = useForm<HttpFormValues>();
  const { setValue, watch } = form;
  const { method, url } = watch();

  const parsedUrl = new URL(url || "http://localhost:5100/");

  return (
    <HookForm form={form}>
      <main className="min-w-0 flex-1 overflow-y-auto bg-muted/20">
        <div className="mx-auto w-full max-w-[1500px] p-5 md:p-8">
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
                  <InputField name="url" defaultValue="http://localhost:5100//c:201/h:content-type:application-json/test/h:x-key:value/b:hello/d:1" label="Request URL" className="h-9 rounded-xl font-mono text-xs" />
                </div>
                <div className="sm:self-end">
                  <Button disabled className="h-9 w-full sm:w-auto" title="Request sending is being connected">
                    <Send /> Send
                  </Button>
                </div>
              </div>

              <Tabs defaultValue="command" className="mt-6">
                <TabsList className="grid w-full grid-cols-5">
                  <TabsTrigger value="command">command</TabsTrigger>
                  <TabsTrigger value="params">params</TabsTrigger>
                  <TabsTrigger value="header">header</TabsTrigger>
                  <TabsTrigger value="body">body</TabsTrigger>
                </TabsList>

                <TabsContent value="command" className="mt-5 grid gap-4">
                  <div>
                    <h2 className="text-sm font-semibold">Commands in URL</h2>
                    <p className="mt-1 text-xs text-muted-foreground">Click an existing tag to edit its command.</p>
                  </div>
                  <CommandView
                    value={parsedUrl.pathname}
                    options={cmdOptions}
                    onChange={(nextPath) => {
                      const nextUrl = new URL(url || "http://localhost:5100/");
                      nextUrl.pathname = nextPath;
                      setValue("url", nextUrl.toString(), { shouldDirty: true });
                    }}
                  />
                </TabsContent>

                <TabsContent value="params" className="mt-5">
                  <TextareaField name="params" label="Query parameters" placeholder="page=1&limit=20" description="Use URL query-string syntax. Parameters are appended after command segments." />
                </TabsContent>

                <TabsContent value="header" className="mt-5">
                  <TextareaField name="requestHeaders" label={<>Request headers <span className="font-normal text-muted-foreground">(one Name: Value per line)</span></>} placeholder={'Accept: application/json\nX-Request-Id: demo'} />
                </TabsContent>

                <TabsContent value="body" className="mt-5">
                  <MonacoField name="requestBody" label="Request body" language="json" defaultLanguage="json" />
                </TabsContent>
              </Tabs>

            </section>

            <section className="min-h-96 rounded-2xl border bg-background p-5 shadow-sm md:p-6">
              <div className="flex items-center justify-between border-b pb-4">
                <div>
                  <h2 className="text-sm font-semibold">Response</h2>
                  <p className="mt-1 text-xs text-muted-foreground">Your response details will appear here.</p>
                </div>
                <span className="rounded-full bg-muted px-2.5 py-1 text-xs text-muted-foreground">Ready</span>
              </div>
              <div className="flex min-h-72 flex-col items-center justify-center text-center">
                <span className="flex size-12 items-center justify-center rounded-2xl bg-muted font-mono text-sm text-muted-foreground">{method}</span>
                <p className="mt-4 text-sm font-medium">Ready to send</p>
                <p className="mt-1 max-w-xs text-xs leading-5 text-muted-foreground">Send a request to see status, headers, timing, and response body.</p>
              </div>
            </section>
          </div>
        </div>
      </main>
    </HookForm>
  );
}
