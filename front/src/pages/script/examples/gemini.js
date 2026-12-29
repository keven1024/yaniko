export default async function ({ path, params, body }) {
  const { contents, stream } = body?.content ?? {};
  const content = contents?.findLast(({ role }) => !role || role === "user")?.parts;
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

  const modelVersion = path?.match(/models\/([^/:]+)/)?.[1] ?? body?.content?.model ?? "gemini-2.5-flash";
  const responseId = "gemini-" + Date.now();
  const chunk = (text, done) => ({
    modelVersion,
    responseId,
    candidates: [
      {
        index: 0,
        content: { role: "model", parts: [{ text }] },
        ...(done && { finishReason: "STOP" }),
      },
    ],
    ...(done && {
      usageMetadata: { promptTokenCount: 8, candidatesTokenCount: 6, totalTokenCount: 14 },
    }),
  });

  // Use ?alt=sse on the script URL to simulate streamGenerateContent.
  if (params?.alt !== "sse" && !path?.endsWith(":streamGenerateContent") && !stream) {
    await wait();
    return { body: chunk(parts.join(""), true) };
  }

  return {
    protocol: "sse",
    async *body() {
      for (const [index, text] of parts.entries()) {
        await wait(index);
        yield chunk(text, index === parts.length - 1);
      }
    },
  };
}

// Convert command durations to milliseconds.
function toMilliseconds(value) {
  if (!value.trim() || !(value >= 0 && value <= 120)) throw new Error("Expected 0–120 seconds");
  return Math.round(Number(value) * 1000);
}
