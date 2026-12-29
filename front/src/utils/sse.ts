import { createParser } from "eventsource-parser";

export function readSSE(stream: NonNullable<Response["body"]>, onMessages: (messages: string[], size: number) => void) {
  let size = 0;
  const decoder = new TextDecoder();
  let messages: string[] = [];
  const parser = createParser({ onEvent: ({ data }) => messages.push(data) });
  const sink = new WritableStream<Uint8Array>({
    write(chunk) {
      size += chunk.byteLength;
      parser.feed(decoder.decode(chunk, { stream: true }));
      onMessages(messages, size);
      messages = [];
    },
  });
  return stream.pipeTo(sink);
}
