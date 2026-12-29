export default async function ({ body }) {
  const { model = "gpt-4o-mini", stream, stream_options, messages } = body?.content ?? {};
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
