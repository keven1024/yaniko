export default async function ({ path, params, body }) {
  const { contents, stream } = body?.content ?? {};
  const content = contents?.findLast(({ role }) => !role || role === "user")?.parts;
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
