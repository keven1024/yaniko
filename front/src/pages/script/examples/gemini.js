export default function ({ path, params, body }) {
  const modelVersion = path?.match(/models\/([^/:]+)/)?.[1] ?? body?.content?.model ?? "gemini-2.5-flash";
  const responseId = "gemini-" + Date.now();
  const parts = ["Hello", " from", " Yaniko", "!"];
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
  if (params?.alt !== "sse" && !path?.endsWith(":streamGenerateContent") && !body?.content?.stream) {
    return { body: chunk(parts.join(""), true) };
  }

  return {
    protocol: "sse",
    async *body() {
      for (const [index, text] of parts.entries()) {
        await sleep(100);
        yield chunk(text, index === parts.length - 1);
      }
    },
  };
}
