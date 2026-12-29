export default async function ({ body }) {
  const { model = "claude-sonnet-4-6", stream, messages } = body?.content ?? {};
  const content = messages?.findLast(({ role }) => role === "user")?.content;
  const prompt = Array.isArray(content) ? content.map((part) => part.text).join("") : content;

  // Combine commands in the last user prompt. The last value for each command wins.
  const defaultParts = ["Hello", " from", " Yaniko", "!"];
  let parts = defaultParts;
  let delays = [];
  let deadline = Infinity;

  for (const [name, args] of prompt?.startsWith("/") ? cmd(prompt.slice(1)) : []) {
    switch (name) {
      // /b:Hello: World sends two SSE chunks or one joined JSON reply.
      case "b":
      case "body":
        parts = args.length ? args : defaultParts;
        break;
      // /d:1:0.1 waits 1s for the first chunk or JSON reply, then 0.1s per remaining chunk.
      case "d":
      case "delay":
        delays = args.map(toMilliseconds);
        break;
      // /a:2 raises a script error after 2s if still responding. /a stops immediately.
      case "a":
      case "abort":
        deadline = Date.now() + toMilliseconds(args[0] ?? "0");
        break;
    }
  }

  async function wait(index) {
    const ms = delays[index ?? 0] ?? delays.at(-1) ?? (index === undefined ? 0 : 100);
    const remaining = deadline - Date.now();
    if (ms && remaining > 0) await sleep(Math.min(ms, remaining));
    if (Date.now() >= deadline) throw new Error("Response aborted");
  }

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
    await wait();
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
      if (Date.now() >= deadline) throw new Error("Response aborted");
      const event = (type, data = {}) => ({ event: type, data: { type, ...data } });
      yield event("message_start", { message });
      yield event("content_block_start", { index: 0, content_block: { type: "text", text: "" } });
      for (const [index, text] of parts.entries()) {
        await wait(index);
        yield event("content_block_delta", { index: 0, delta: { type: "text_delta", text } });
      }
      yield event("content_block_stop", { index: 0 });
      yield event("message_delta", { delta: stop, usage });
      yield event("message_stop");
    },
  };
}

// Convert command durations to milliseconds.
function toMilliseconds(value) {
  if (!value.trim() || !(value >= 0 && value <= 120)) throw new Error("Expected 0–120 seconds");
  return Math.round(Number(value) * 1000);
}
