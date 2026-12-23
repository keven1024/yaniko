export default function () {
  return {
    protocol: "sse",
    *body() {
      yield { event: "message_start", data: { type: "message_start" } };
      yield { event: "delta", data: "hello" };
      yield "[DONE]";
    },
  };
}
