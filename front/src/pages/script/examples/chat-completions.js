/* POST 请求体示例（复制下一行） / Sample POST body (copy the next line)
{"model":"gpt-4o-mini","messages":[{"role":"user","content":"/tt:100/it:80%/cr:90%/d:0.1/rt:25%"}],"stream":true,"stream_options":{"include_usage":true}}
*/

export default async function ({ body }) {
  const { model = "gpt-4o-mini", stream, stream_options, messages } = body?.content ?? {};
  const content = messages?.findLast(({ role }) => role === "user")?.content;
  const prompt = Array.isArray(content) ? content.map((part) => part.text).join("") : content;

  // 在最后一条用户消息中组合指令。重复指定时以最后一次为准。
  // Combine commands in the last user prompt. The last value for each command wins.
  let parts;
  let delays = [];
  let deadline = Infinity;
  const tokens = {};

  for (const [name, args] of prompt?.startsWith("/") ? cmd(prompt.slice(1)) : []) {
    switch (name) {
      // /b:Hello: World 在 SSE 中分两次发送，在 JSON 中合并为一条回复。
      // /b:Hello: World sends two SSE chunks or one joined JSON reply.
      case "b":
      case "body":
        parts = args.length ? args : undefined;
        break;
      // /d:1:0.1 让首个文本分片或 JSON 回复等待 1 秒，后续每个分片等待 0.1 秒。
      // /d:1:0.1 waits 1s for the first chunk or JSON reply, then 0.1s per remaining chunk.
      case "d":
      case "delay":
        delays = args.map(toMilliseconds);
        break;
      // /a:2 在 2 秒后仍未完成时抛出脚本异常。/a 立即中止。
      // /a:2 raises a script error after 2s if still responding. /a stops immediately.
      case "a":
      case "abort":
        deadline = Date.now() + toMilliseconds(args[0] ?? "0");
        break;
      // /tt:1000 将总 token 数设为 1000。
      // /tt:1000 sets the total number of tokens.
      case "tt":
      case "total_token":
        tokens.total = args[0] ?? "";
        break;
      // /it:800 指定输入量，/it:80% 按总量的 80% 计算。
      // /it:800 or /it:80% of the total.
      case "it":
      case "input_token":
        tokens.input = args[0] ?? "";
        break;
      // /ot:200 指定输出量，/ot:20% 按总量的 20% 计算。
      // /ot:200 or /ot:20% of the total.
      case "ot":
      case "output_token":
        tokens.output = args[0] ?? "";
        break;
      // /cr:720 指定缓存读取量，/cr:90% 按输入量的 90% 计算。
      // /cr:720 or /cr:90% of input tokens.
      case "cr":
      case "cache_read_token":
        tokens.read = args[0] ?? "";
        break;
      // /rt:50 指定推理用量，/rt:25% 按输出量的 25% 计算。
      // /rt:50 or /rt:25% of output tokens.
      case "rt":
      case "reasoning_token":
        tokens.reasoning = args[0] ?? "";
        break;
    }
  }

  // 解析完所有指令后再计算百分比，指令顺序不限。
  // Resolve percentages after parsing so commands can appear in any order.
  const total = count(tokens.total);
  let inputTokens = count(tokens.input, total);
  let outputTokens = count(tokens.output, total, tokens.input);
  // 只指定 tt 时按默认的 8:6 分配输入和输出。指定其中一项时，用总量减去该项得到另一项。
  // With only tt, keep the default 8:6 split. Otherwise infer the missing share.
  if (total !== undefined) {
    inputTokens ??= outputTokens === undefined ? Math.round((total * 8) / 14) : total - outputTokens;
    outputTokens ??= total - inputTokens;
    if (inputTokens < 0 || outputTokens < 0 || inputTokens + outputTokens !== total) {
      throw new Error("Input and output tokens must add up to total_token");
    }
  }

  const cached = count(tokens.read, inputTokens) ?? 0;
  const reasoning = count(tokens.reasoning, outputTokens) ?? 0;
  inputTokens ??= Math.max(8, cached);
  outputTokens ??= Math.max(6, reasoning);
  if (cached > inputTokens || reasoning > outputTokens) throw new Error("Cache or reasoning exceeds its token budget");

  // 使用 token 指令且未指定 /b 时，每个单词模拟一个可见 token，最多分为 64 个分片。
  // Without /b, simulate one visible token per word and batch long replies into at most 64 chunks.
  if (!parts && Object.keys(tokens).length) {
    const visible = outputTokens - reasoning;
    if (visible > 1_000_000) throw new Error("Generated text exceeds 1,000,000 tokens");
    const size = Math.max(1, Math.ceil(visible / 64));
    parts = [];
    for (let start = 0; start < visible; start += size) {
      const length = Math.min(size, visible - start);
      const words = Array.from({ length }, (_, i) => ((start + i) % 2 ? "lai" : "cai"));
      parts.push((start ? " " : "") + words.join(" "));
    }
    if (!visible) parts.push("");
  }
  parts ??= ["Hello", " from", " Yaniko", "!"];

  async function wait(index) {
    const ms = delays[index ?? 0] ?? delays.at(-1) ?? (index === undefined ? 0 : 100);
    const remaining = deadline - Date.now();
    if (ms && remaining > 0) await sleep(Math.min(ms, remaining));
    if (Date.now() >= deadline) throw new Error("Response aborted");
  }

  const created = Math.floor(Date.now() / 1000);
  const base = { id: "chatcmpl-" + created, created, model };
  const usage = {
    prompt_tokens: inputTokens,
    completion_tokens: outputTokens,
    total_tokens: inputTokens + outputTokens,
    prompt_tokens_details: { cached_tokens: cached },
    completion_tokens_details: { reasoning_tokens: reasoning },
  };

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

// 将指令中的秒数换算为毫秒。
// Convert command durations to milliseconds.
function toMilliseconds(value) {
  if (!value.trim() || !(value >= 0 && value <= 120)) throw new Error("Expected 0–120 seconds");
  return Math.round(Number(value) * 1000);
}

// 百分比的计算基数为总量、输入量或输出量。
// Percentages require a total, input or output count as their base.
function count(value, base, paired) {
  if (value === undefined) return;
  if (/^\d+$/.test(value) && Number.isSafeInteger(Number(value))) return Number(value);
  if (/^\d+(?:\.\d+)?%$/.test(value)) {
    if (base === undefined) throw new Error("A percentage requires a matching tt, it or ot count");
    const percent = Number(value.slice(0, -1));
    // 互补比例一起取整，确保奇数总量按 50% 和 50% 分配后仍保持总量不变。
    // Round complementary shares together so 50% + 50% also works for odd totals.
    if (paired?.endsWith("%") && Number(paired.slice(0, -1)) + percent === 100) {
      return base - count(paired, base);
    }
    if (percent <= 100) return Math.round((base * percent) / 100);
  }
  throw new Error("Expected a non-negative integer or 0–100%");
}
