export default function ({ body }) {
  const { model = "claude-sonnet-4-6", stream } = body?.content ?? {};
  const parts = ["Hello", " from", " Yaniko", "!"];
  const message = {
    id: "msg_" + Date.now(),
    type: "message",
    role: "assistant",
    model,
    content: [],
    stop_reason: null,
    stop_sequence: null,
    usage: { input_tokens: 8, output_tokens: 0 },
  };
  const stop = { stop_reason: "end_turn", stop_sequence: null };
  const usage = { output_tokens: 6 };

  if (!stream) {
    return {
      body: {
        ...message,
        ...stop,
        usage: { ...message.usage, ...usage },
        content: [{ type: "text", text: parts.join("") }],
      },
    };
  }

  return {
    protocol: "sse",
    async *body() {
      const event = (type, data = {}) => ({ event: type, data: { type, ...data } });
      yield event("message_start", { message });
      yield event("content_block_start", { index: 0, content_block: { type: "text", text: "" } });
      for (const text of parts) {
        await sleep(100);
        yield event("content_block_delta", { index: 0, delta: { type: "text_delta", text } });
      }
      yield event("content_block_stop", { index: 0 });
      yield event("message_delta", { delta: stop, usage });
      yield event("message_stop");
    },
  };
}
