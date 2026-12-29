export default async function ({ body }) {
  const { model = "gpt-4o-mini", stream, input } = body?.content ?? {};
  const content = typeof input === "string" ? input : input?.findLast(({ role }) => role === "user")?.content;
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

  const created_at = Math.floor(Date.now() / 1000);
  const response = {
    id: "resp_" + created_at,
    object: "response",
    created_at,
    model,
    status: "in_progress",
    output: [],
    usage: null,
    error: null,
  };
  const item = {
    id: "msg_" + created_at,
    type: "message",
    role: "assistant",
    status: "in_progress",
    content: [],
  };
  const part = { type: "output_text", text: parts.join(""), annotations: [] };
  const message = { ...item, status: "completed", content: [part] };
  const completed = {
    ...response,
    status: "completed",
    output: [message],
    usage: { input_tokens: 8, output_tokens: 6, total_tokens: 14 },
  };
  if (!stream) {
    await wait();
    return { body: completed };
  }

  return {
    protocol: "sse",
    async *body() {
      if (Date.now() >= deadline) throw new Error("Response aborted");
      let sequence_number = 0;
      const event = (type, data) => ({
        event: type,
        data: { type, sequence_number: sequence_number++, ...data },
      });
      const index = { item_id: item.id, output_index: 0, content_index: 0 };
      yield event("response.created", { response });
      yield event("response.in_progress", { response });
      yield event("response.output_item.added", { output_index: 0, item });
      yield event("response.content_part.added", { ...index, part: { ...part, text: "" } });
      for (const [i, delta] of parts.entries()) {
        await wait(i);
        yield event("response.output_text.delta", { ...index, delta, logprobs: [] });
      }
      yield event("response.output_text.done", { ...index, text: part.text, logprobs: [] });
      yield event("response.content_part.done", { ...index, part });
      yield event("response.output_item.done", { output_index: 0, item: message });
      yield event("response.completed", { response: completed });
    },
  };
}

// Convert command durations to milliseconds.
function toMilliseconds(value) {
  if (!value.trim() || !(value >= 0 && value <= 120)) throw new Error("Expected 0–120 seconds");
  return Math.round(Number(value) * 1000);
}
