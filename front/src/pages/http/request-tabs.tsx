import { useEffect, useMemo, useRef } from "react";
import { useFormContext, useWatch } from "react-hook-form";
import { useLatest } from "react-use";
import { CommandView, type CommandOptions } from "@/components/command-view";
import { InputField, KeyValueField, MonacoField, MonacoWithSelectField, SelectField } from "@/components/field";
import type { KeyValueItem } from "@/components/key-value-editor";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { splitUnescaped } from "@/utils/command";
import { decodeUrl, encodeUrl } from "@/utils/url";

type RequestFormValues = {
  url?: string;
  params?: KeyValueItem[];
  headers?: KeyValueItem[];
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
    Fields: [{ com: MonacoWithSelectField, key: "value", label: "Body", options: ["json", "javascript", "html", "css", "plaintext"], height: "260px" }],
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
  const url = useWatch({ control, name: "url" }) ?? "";
  const params = useWatch({ control, name: "params" });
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

  // URL -> form params. This effect is intentionally one-way: it only runs
  // when the URL changes, so editing params cannot be immediately overwritten.
  useEffect(() => {
    if (paramsRef.current && serializeParams(paramsRef.current) === currentSearch) return;

    syncingUrlToParamsRef.current = true;
    setValue("params", searchParamItems, { shouldDirty: false });
  }, [currentSearch, paramsRef, searchParamItems, setValue]);

  // Form params -> URL. The serialized query is the loop breaker.
  useEffect(() => {
    if (!params) return;
    if (syncingUrlToParamsRef.current) {
      syncingUrlToParamsRef.current = false;
      return;
    }

    const nextSearch = serializeParams(params);
    if (nextSearch === currentSearch) return;

    const nextUrl = new URL(encodeUrl(url || "http://localhost:5100/"));
    nextUrl.search = nextSearch;
    setValue("url", decodeUrl(nextUrl.toString()), { shouldDirty: true });
  }, [currentSearch, params, setValue, url]);


  const tabs = [
    {
      key: "command",
      label: "Commands",
      com: (
        <CommandView
          value={decodeUrl(pathname)}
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
      com: (
        <KeyValueField
          name="params"
          placeholder={'page: 1\nlimit: 20'}
        />
      ),
    },
    {
      key: "header",
      label: "Headers",
      com: (
        <KeyValueField
          name="headers"
          placeholder={'Accept: application/json\nX-Request-Id: demo'}
        />
      ),
    },
    {
      key: "body",
      label: "Body",
      com: <MonacoField name="requestBody" language="json" defaultLanguage="json" height="260px" className="rounded-lg" />,
    },
  ];

  return (
    <Tabs defaultValue="command" className="gap-0">
      <TabsList
        variant="line"
        className="h-10 w-full shrink-0 justify-start gap-1 rounded-none border-b bg-transparent px-3 pt-1"
      >
        {tabs.map(({ key, label }) => (
          <TabsTrigger
            key={key}
            value={key}
            className="flex-none px-2.5 pb-2 pt-1 text-xs text-muted-foreground group-data-horizontal/tabs:after:bottom-0 dark:text-muted-foreground"
          >
            {label}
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
