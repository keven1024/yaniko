export default function ({ body }) {
  const { model = "gpt-4o-mini", stream } = body?.content ?? {};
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
  const parts = ["Hello", " from", " Yaniko", "!"];
  const part = { type: "output_text", text: parts.join(""), annotations: [] };
  const message = { ...item, status: "completed", content: [part] };
  const completed = {
    ...response,
    status: "completed",
    output: [message],
    usage: { input_tokens: 8, output_tokens: 6, total_tokens: 14 },
  };
  if (!stream) return { body: completed };

  return {
    protocol: "sse",
    async *body() {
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
      for (const delta of parts) {
        await sleep(100);
        yield event("response.output_text.delta", { ...index, delta, logprobs: [] });
      }
      yield event("response.output_text.done", { ...index, text: part.text, logprobs: [] });
      yield event("response.content_part.done", { ...index, part });
      yield event("response.output_item.done", { output_index: 0, item: message });
      yield event("response.completed", { response: completed });
    },
  };
}
