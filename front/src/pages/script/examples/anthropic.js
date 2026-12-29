export default async function ({ body }) {
  const { model = "claude-sonnet-4-6", stream, messages } = body?.content ?? {};
  const content = messages?.findLast(({ role }) => role === "user")?.content;
  const prompt = Array.isArray(content) ? content.map((part) => part.text).join("") : content;

  // /b:Hello: World/d:0.5:0.1/a:2 (seconds)
  const aliases = { b: "body", d: "delay", a: "abort" };
  const {
    body: chunks,
    delay,
    abort,
  } = Object.fromEntries(cmd(prompt?.startsWith("/") ? prompt.slice(1) : "").map(([name, args]) => [aliases[name] ?? name, args]));
  const parts = chunks?.length ? chunks : ["Hello", " from", " Yaniko", "!"];
  const deadline = abort ? Date.now() + toMilliseconds(abort[0] ?? "0") : Infinity;
  const delays = delay?.map(toMilliseconds);
  async function wait(index) {
    const ms = delays?.[index ?? 0] ?? delays?.at(-1) ?? (index === undefined ? 0 : 100);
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
