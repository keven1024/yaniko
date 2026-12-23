export default function ({ body }) {
  const { model = "gpt-4o-mini", stream, stream_options } = body?.content ?? {};
  const created = Math.floor(Date.now() / 1000);
  const base = { id: "chatcmpl-" + created, created, model };
  const parts = ["Hello", " from", " Yaniko", "!"];
  const usage = { prompt_tokens: 8, completion_tokens: 6, total_tokens: 14 };

  if (!stream) {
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
      yield delta({ role: "assistant", content: "" });
      for (const content of parts) {
        await sleep(100);
        yield delta({ content });
      }
      yield delta({}, "stop");
      if (stream_options?.include_usage) yield { ...chunk, choices: [], usage };
      yield "[DONE]";
    },
  };
}
