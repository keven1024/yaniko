import { useState } from "react";
import { encodeUrl } from "@/utils/url";
import { requestInit, type HttpFormValues } from "./request-init";

type HttpData = {
  status: number;
  headers: Headers;
  body: string;
  duration: number;
  size: number;
};

type EventData = {
  type: "in" | "out" | "connect" | "disconnect";
  body: string;
  createdAt: number;
};

export type ResponseResult = {
  protocol?: "http" | "sse" | "ws";
  data: HttpData | EventData[];
};

export function useRequest() {
  const [result, setResult] = useState<ResponseResult>();

  async function send(values: HttpFormValues, signal: AbortSignal) {
    setResult(undefined);
    const start = performance.now();
    const response = await fetch(encodeUrl(values.url), { ...requestInit(values), signal });
    const bytes = await response.arrayBuffer();
    setResult({
      status: response.status,
      headers: response.headers,
      duration: performance.now() - start,
      size: bytes.byteLength,
      body: new TextDecoder().decode(bytes),
    });
  }

  return { result, send };
}
