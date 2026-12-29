export default async function ({ body }) {
  const { model = "gpt-4o-mini", stream, stream_options, messages } = body?.content ?? {};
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

  const created = Math.floor(Date.now() / 1000);
  const base = { id: "chatcmpl-" + created, created, model };
  const usage = { prompt_tokens: 8, completion_tokens: 6, total_tokens: 14 };

  if (!stream) {
    await wait();
    const message = { role: "assistant", content: parts.join("") };
    return {
      body: {
        ...base,
        object: "chat.completion",
        usage,
        choices: [{ index: 0, message, finish_reason: "stop" }],
      },
    };
  }

  const chunk = { ...base, object: "chat.completion.chunk" };
  const delta = (delta, finish_reason = null) => ({
    ...chunk,
    choices: [{ index: 0, delta, finish_reason }],
  });

  return {
    protocol: "sse",
    async *body() {
      if (Date.now() >= deadline) throw new Error("Response aborted");
      yield delta({ role: "assistant", content: "" });
      for (const [index, content] of parts.entries()) {
        await wait(index);
        yield delta({ content });
      }
      yield delta({}, "stop");
      if (stream_options?.include_usage) yield { ...chunk, choices: [], usage };
      yield "[DONE]";
    },
  };
}

// Convert command durations to milliseconds.
function toMilliseconds(value) {
  if (!value.trim() || !(value >= 0 && value <= 120)) throw new Error("Expected 0–120 seconds");
  return Math.round(Number(value) * 1000);
}
