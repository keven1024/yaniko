type WebSocketOptions = {
  signal?: AbortSignal;
  onOpen?: (socket: WebSocket) => void;
  onMessage?: (event: MessageEvent<string | Blob>) => void;
};

// 连接关闭时返回原始关闭事件，由调用方判断是否正常结束。
export function connectWebSocket(url: string | URL, { signal, onOpen, onMessage }: WebSocketOptions) {
  return new Promise<CloseEvent>((resolve) => {
    signal?.throwIfAborted();
    const socket = new WebSocket(url);
    const close = () => socket.close(1000);
    signal?.addEventListener("abort", close, { once: true });
    socket.onopen = () => onOpen?.(socket);
    socket.onmessage = onMessage ?? null;
    socket.onclose = (event) => {
      signal?.removeEventListener("abort", close);
      resolve(event);
    };
  });
}
