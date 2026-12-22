export const examples = [
  {
    id: "Request info",
    source: `export default function ({ method, path, body }) {
  return {
    status: 200,
    body: [JSON.stringify({ method, path })],
  };
}`,
  },
  {
    id: "JSON response",
    source: `export default function () {
  return {
    status: 200,
    headers: { "content-type": "application/json" },
    body: [JSON.stringify({ ok: true })],
  };
}`,
  },
  {
    id: "SSE",
    source: `export default function* () {
  yield { event: "message_start", data: { type: "message_start" } };
  yield { event: "delta", data: "hello" };
  yield "[DONE]";
}`,
  },
];
