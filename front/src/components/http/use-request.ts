import { useState } from "react";
import { readSSE } from "@/utils/sse";
import { encodeUrl } from "@/utils/url";
import { connectWebSocket } from "@/utils/websocket";
import { buildHttpFetchConfig, type HttpFormValues } from "./fetch-config";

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

  function append(type: EventData["type"], messages: string | string[]) {
    const events = (Array.isArray(messages) ? messages : [messages]).map((body) => ({ type, body, createdAt: Date.now() }));
    setResult((prev) => (Array.isArray(prev?.data) ? { ...prev, data: [...prev.data, ...events].slice(-1000) } : prev));
  }

  async function send(values: HttpFormValues, signal: AbortSignal) {
    const url = encodeUrl(values.url);
    if (values.method === "WebSocket") {
      setResult({ protocol: "ws", data: [] });
      const { code, reason, wasClean } = await connectWebSocket(url, {
        signal,
        onOpen: () => append("connect", "Connected"),
        onMessage: ({ data }) => append("in", typeof data === "string" ? data : `Binary message (${data.size} bytes)`),
      });
      append("disconnect", `Disconnected (${code}) ${reason}`.trim());
      if (!wasClean && !signal.aborted) throw new Error(reason || `WebSocket closed (${code})`);
      return;
    }

    setResult(undefined);
    const start = performance.now();
    const response = await fetch(url, { ...buildHttpFetchConfig(values), signal });
    const { status, headers, body } = response;
    if (body && headers.get("content-type")?.split(";")[0].trim().toLowerCase() === "text/event-stream") {
      setResult({ protocol: "sse", data: [] });
      return readSSE(body, (messages) => append("in", messages));
    }

    const bytes = await response.arrayBuffer();
    setResult({
      protocol: "http",
      data: {
        status,
        headers,
        duration: performance.now() - start,
        size: bytes.byteLength,
        body: new TextDecoder().decode(bytes),
      },
    });
  }

  return { result, send };
}
