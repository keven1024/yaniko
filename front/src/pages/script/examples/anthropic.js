/* POST 请求体示例（复制下一行） / Sample POST body (copy the next line)
{"model":"claude-sonnet-4-6","max_tokens":100,"messages":[{"role":"user","content":"/tt:100/it:80%/cr:90%/d:0.1/cw:5%"}],"stream":true}
*/

export default async function ({ body }) {
  const { model = "claude-sonnet-4-6", stream, messages } = body?.content ?? {};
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
      // /cw:40 指定缓存写入量，/cw:5% 按输入量的 5% 计算。
      // /cw:40 or /cw:5% of input tokens.
      case "cw":
      case "cache_write_token":
        tokens.write = args[0] ?? "";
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
  const written = count(tokens.write, inputTokens, tokens.read) ?? 0;
  inputTokens ??= Math.max(8, cached + written);
  outputTokens ??= 6;
  if (cached + written > inputTokens) throw new Error("Cache reads and writes exceed input tokens");

  // 使用 token 指令且未指定 /b 时，每个单词模拟一个可见 token，最多分为 64 个分片。
  // Without /b, simulate one visible token per word and batch long replies into at most 64 chunks.
  if (!parts && Object.keys(tokens).length) {
    const visible = outputTokens;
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

  const message = {
    id: "msg_" + Date.now(),
    type: "message",
    role: "assistant",
    model,
    content: [],
    stop_reason: null,
    stop_sequence: null,
    usage: {
      input_tokens: inputTokens - cached - written,
      cache_read_input_tokens: cached,
      cache_creation_input_tokens: written,
      output_tokens: 0,
    },
  };
  const stop = { stop_reason: "end_turn", stop_sequence: null };
  const usage = { output_tokens: outputTokens };

  if (!stream) {
    await wait();
    return {
      body: {
        ...message,
        ...stop,
        usage: { ...message.usage, ...usage },
        content: [{ type: "text", text: parts.join("") }],
      },
    };
  }

  return {
    protocol: "sse",
    async *body() {
      if (Date.now() >= deadline) throw new Error("Response aborted");
      const event = (type, data = {}) => ({ event: type, data: { type, ...data } });
      yield event("message_start", { message });
      yield event("content_block_start", { index: 0, content_block: { type: "text", text: "" } });
      for (const [index, text] of parts.entries()) {
        await wait(index);
        yield event("content_block_delta", { index: 0, delta: { type: "text_delta", text } });
      }
      yield event("content_block_stop", { index: 0 });
      yield event("message_delta", { delta: stop, usage });
      yield event("message_stop");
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
