import { useEffect, useMemo, useRef } from "react";
import { useFormContext, useWatch } from "react-hook-form";
import { useLatest } from "react-use";
import { CommandView, type CommandOptions } from "@/components/command-view";
import { InputField, KeyValueField, MonacoWithSelectField, SelectField } from "@/components/field";
import type { KeyValueItem } from "@/components/key-value-editor";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { splitUnescaped } from "@/utils/command";
import { decodeUrl, encodeUrl } from "@/utils/url";
import RequestBody, { type RequestBodyValues } from "./request-body";

type RequestFormValues = {
  url?: string;
  params?: KeyValueItem[];
  headers?: KeyValueItem[];
  body: RequestBodyValues;
};

const cmdOptions: CommandOptions[] = [
  {
    label: "status",
    prefix: ["c", "code"],
    Fields: [
      {
        com: InputField,
        key: "value",
        label: "Status code",
        rules: {
          required: "Status code is required",
          validate: (value) => {
            const status = Number(value);
            return Number.isInteger(status) && status >= 200 && status <= 599 ? true : "Status code must be between 200 and 599";
          },
        },
      },
    ],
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
    Fields: [
      { com: MonacoWithSelectField, key: "value", label: "Body", options: ["json", "javascript", "html", "css", "plaintext"], height: "260px" },
    ],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: 'Set the response body, for example b:{"ok":true}.',
  },
  {
    label: "delay",
    prefix: ["d", "delay"],
    Fields: [{ com: InputField, key: "value", label: "Delay", placeholder: "1 or 1:2:3" }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Use d:1 for a fixed delay or d:1:2:3 for staged delays. Each delay can be 0–120 seconds.",
  },
  {
    label: "abort",
    prefix: ["a", "abort"],
    Fields: [
      {
        com: InputField,
        key: "value",
        label: "Abort after (seconds)",
        placeholder: "0",
        rules: {
          validate: (value) => {
            if (!value) return true;
            const seconds = Number(value);
            return (seconds >= 0 && seconds <= 120) || "Enter a duration between 0 and 120 seconds";
          },
        },
      },
    ],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: ({ value }, command) => (value ? `${command}:${value}` : command),
    desc: "Leave blank or enter 0 to abort immediately. Use a:2.5 to abort after 2.5 seconds if the response is still pending.",
  },
  {
    label: "encoding",
    prefix: ["e", "encoding"],
    Fields: [
      {
        com: SelectField,
        key: "value",
        label: "Encoding",
        options: ["gzip", "deflate", "br", "zstd", "identity", "none"].map((value) => ({ value, label: value })),
        rules: { required: "Encoding is required" },
      },
    ],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Set the response encoding, for example e:gzip.",
  },
  {
    label: "script",
    prefix: ["s", "script"],
    Fields: [{ com: InputField, key: "value", label: "Script ID", rules: { required: "Script ID is required" } }],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":")[1] }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "Run a saved script by ID.",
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
  {
    label: "keepalive",
    prefix: ["ka", "keepalive"],
    Fields: [
      {
        com: InputField,
        key: "value",
        label: "Idle interval (seconds)",
        placeholder: "15",
        rules: {
          required: "Interval is required",
          validate: (value) => {
            const seconds = Number(value);
            return String(value).trim() && seconds >= 0 && seconds <= 120 ? true : "Interval must be between 0 and 120 seconds";
          },
        },
      },
    ],
    cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
    formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
    desc: "SSE sends a keep-alive comment after 15 idle seconds by default. Use ka:5 for 5 seconds or ka:0 to disable it.",
  },
];

const commandPrefixes = new Set(cmdOptions.flatMap(({ prefix }) => prefix));

function tabIndicator(content: boolean | number) {
  if (content === true) {
    return (
      <span className="size-1.5 rounded-full bg-green-500">
        <span className="sr-only">Has content</span>
      </span>
    );
  }
  return typeof content === "number" && content > 0 ? <span className="text-xs tabular-nums optional:75">{content}</span> : null;
}

function isSelectedParam(item: KeyValueItem) {
  return item.active !== false;
}

function serializeParams(params: KeyValueItem[]) {
  const searchParams = new URLSearchParams();

  for (const { key, value } of params.filter(isSelectedParam)) {
    if (key === undefined && value === undefined) continue;
    searchParams.append(key ?? "", value ?? "");
  }

  return searchParams.toString();
}

export default function RequestTabs() {
  const { control, setValue } = useFormContext<RequestFormValues>();
  const [url = "", params, headers, body] = useWatch({
    control,
    name: ["url", "params", "headers", "body"],
  });
  const paramsRef = useLatest(params);
  const syncingUrlToParamsRef = useRef(false);

  const { pathname, searchParams } = useMemo(() => {
    try {
      return new URL(encodeUrl(url || "http://localhost:5100/"));
    } catch {
      return new URL("http://localhost:5100/");
    }
  }, [url]);

  const currentSearch = searchParams.toString();
  const searchParamItems = useMemo(
    () => [...new URLSearchParams(currentSearch).entries()].map(([key, value]) => ({ key, value, active: true })),
    [currentSearch],
  );

  // 只在 URL 的查询参数变化时更新 Params，避免覆盖用户正在编辑的内容。
  useEffect(() => {
    if (paramsRef.current && serializeParams(paramsRef.current) === currentSearch) return;

    syncingUrlToParamsRef.current = true;
    setValue("params", searchParamItems, { shouldDirty: false });
  }, [currentSearch, paramsRef, searchParamItems, setValue]);

  // 编辑 Params 后，把勾选的参数写回 URL。
  useEffect(() => {
    if (!params) return;
    // 如果这次更新来自 URL，就跳过回写，避免用旧的 Params 覆盖新 URL。
    if (syncingUrlToParamsRef.current) {
      syncingUrlToParamsRef.current = false;
      return;
    }

    const nextSearch = serializeParams(params);
    // 拼出的查询字符串和 URL 里的一样，就不用再更新了。
    if (nextSearch === currentSearch) return;

    const nextUrl = new URL(encodeUrl(url || "http://localhost:5100/"));
    nextUrl.search = nextSearch;
    setValue("url", decodeUrl(nextUrl.toString()), { shouldDirty: true });
  }, [currentSearch, params, setValue, url]);

  const path = decodeUrl(pathname);
  const tabs = [
    {
      key: "command",
      label: "Commands",
      getContentIndicator: () => splitUnescaped(path, "/").filter((part) => commandPrefixes.has(splitUnescaped(part, ":")[0])).length,
      com: (
        <CommandView
          value={path}
          options={cmdOptions}
          onChange={(nextPath) => {
            const nextUrl = new URL(encodeUrl(url || "http://localhost:5100/"));
            nextUrl.pathname = encodeUrl(nextPath);
            setValue("url", decodeUrl(nextUrl.toString()), { shouldDirty: true });
          }}
        />
      ),
    },
    {
      key: "params",
      label: "Params",
      getContentIndicator: () => params?.filter(({ active, key, value }) => active !== false && (key?.trim() || value?.trim())).length ?? 0,
      com: <KeyValueField name="params" placeholder={"page: 1\nlimit: 20"} />,
    },
    {
      key: "header",
      label: "Headers",
      getContentIndicator: () => headers?.filter(({ active, key }) => active !== false && key?.trim()).length ?? 0,
      com: <KeyValueField name="headers" placeholder={"Accept: application/json\nX-Request-Id: demo"} />,
    },
    {
      key: "body",
      label: "Body",
      getContentIndicator: () => (body?.type ?? "none") !== "none",
      com: <RequestBody />,
    },
  ];

  return (
    <Tabs defaultValue="command" className="gap-0">
      <TabsList className="w-full shrink-0 justify-start gap-1 rounded-none border-b bg-transparent px-3 group-data-horizontal/tabs:h-10">
        {tabs.map(({ key, label, getContentIndicator }) => (
          <TabsTrigger
            key={key}
            value={key}
            className="h-7 flex-none px-2.5 text-xs text-muted-foreground data-active:bg-secondary! data-active:text-secondary-foreground! data-active:hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)]!"
          >
            {label}
            {tabIndicator(getContentIndicator())}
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
