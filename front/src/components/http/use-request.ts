import { nanoid } from "nanoid";
import { useTranslation } from "react-i18next";
import { useState } from "react";
import { readSSE } from "@/utils/sse";
import { encodeUrl } from "@/utils/url";
import { connectWebSocket } from "@/utils/websocket";
import { buildHttpFetchConfig, type HttpFormValues } from "./fetch-config";

type HttpMetadata = {
  status: number;
  headers: Headers;
  duration: number;
  size: number;
};

type EventData = {
  id: string;
  type: "in" | "out" | "connect" | "disconnect";
  body: string;
  createdAt: number;
};

export type ResponseResult =
  | (HttpMetadata & { protocol: "http"; data: string })
  | (HttpMetadata & { protocol: "sse"; data: EventData[] })
  | { protocol: "ws"; headers?: never; data: EventData[] };

export function useRequest() {
  const { t } = useTranslation();
  const [result, setResult] = useState<ResponseResult>();
  const [socket, setSocket] = useState<WebSocket>();

  function append(type: EventData["type"], messages: string | string[], progress?: Pick<HttpMetadata, "size" | "duration">) {
    const events = (Array.isArray(messages) ? messages : [messages]).map((body) => ({ id: nanoid(), type, body, createdAt: Date.now() }));
    setResult((prev) => {
      if (!prev || prev.protocol === "http") return prev;
      return { ...prev, ...progress, data: events.length ? [...prev.data, ...events].slice(-1000) : prev.data };
    });
  }

  function sendMessage(message: string) {
    if (socket?.readyState !== WebSocket.OPEN) return;
    socket.send(message);
    append("out", message);
  }

  async function send(values: HttpFormValues, signal: AbortSignal) {
    const url = encodeUrl(values.url);
    if (values.method === "WebSocket") {
      setResult({ protocol: "ws", data: [] });
      const { code, reason, wasClean } = await connectWebSocket(url, {
        signal,
        onOpen: (socket) => {
          setSocket(socket);
          append("connect", t("client.response.events.connected"));
        },
        onMessage: ({ data }) =>
          append("in", typeof data === "string" ? data : t("client.response.events.binaryMessage", { count: data.size, size: data.size })),
      });
      setSocket(undefined);
      append("disconnect", t("client.response.events.disconnectedDetail", { code, reason }).trim());
      if (!wasClean && !signal.aborted) throw new Error(reason || t("client.response.events.closedError", { code }));
      return;
    }

    setResult(undefined);
    const start = performance.now();
    const response = await fetch(url, { ...buildHttpFetchConfig(values), signal });
    const { status, headers, body } = response;
    if (body && headers.get("content-type")?.split(";")[0].trim().toLowerCase() === "text/event-stream") {
      setResult({ protocol: "sse", status, headers, duration: performance.now() - start, size: 0, data: [] });
      return readSSE(body, (messages, size) => append("in", messages, { size, duration: performance.now() - start }));
    }

    const bytes = await response.arrayBuffer();
    setResult({
      protocol: "http",
      headers,
      status,
      duration: performance.now() - start,
      size: bytes.byteLength,
      data: new TextDecoder().decode(bytes),
    });
  }

  return { result, send, sendMessage: socket ? sendMessage : undefined };
}
