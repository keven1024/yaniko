import type { KeyValueItem } from "@/components/key-value-editor";
import type { RequestBodyValues } from "./request-body";

export type HttpFormValues = {
  method: string;
  url: string;
  params?: KeyValueItem[];
  headers?: KeyValueItem[];
  body?: RequestBodyValues;
  message?: string;
};

const contentTypes = {
  text: "text/plain",
  json: "application/json",
  html: "text/html",
  xml: "application/xml",
  javascript: "application/javascript",
};

function entries(items: KeyValueItem[] = []) {
  return items.flatMap<[string, string]>(({ active, key, value }) => (active !== false && key?.trim() && value?.trim() ? [[key, value]] : []));
}

export function buildHttpFetchConfig({ method, headers, body }: HttpFormValues): RequestInit {
  const init = { method: method.toUpperCase(), headers: new Headers(entries(headers)) };
  if (init.method === "GET" || init.method === "HEAD") return init;

  switch (body?.type) {
    case "formdata": {
      const data = new FormData();
      for (const [key, value] of entries(body.formdata)) data.append(key, value);
      return { ...init, body: data };
    }
    case "urlencoded":
      return { ...init, body: new URLSearchParams(entries(body.urlencoded)) };
    case "raw":
      if (!init.headers.has("Content-Type")) init.headers.set("Content-Type", contentTypes[body.language ?? "json"]);
      return { ...init, body: body.raw ?? "" };
    case "binary":
      if (body.binary && !init.headers.has("Content-Type")) {
        init.headers.set("Content-Type", body.binary.type || "application/octet-stream");
      }
      return { ...init, body: body.binary };
    default:
      return init;
  }
}
