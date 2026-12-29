import { createParser } from "eventsource-parser";

export function readSSE(stream: NonNullable<Response["body"]>, onMessages: (messages: string[]) => void) {
  let messages: string[] = [];
  const parser = createParser({ onEvent: ({ data }) => messages.push(data) });
  const sink = new WritableStream<string>({
    write(chunk) {
      parser.feed(chunk);
      if (messages.length) onMessages(messages);
      messages = [];
    },
  });
  return stream.pipeThrough(new TextDecoderStream()).pipeTo(sink);
}
