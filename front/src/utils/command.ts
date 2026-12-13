export type CommandHandler<T> = (result: T, command: string, args: string[], index: number) => T;

/**
 * 按分隔符切分字符串，保留反斜杠和它后面的字符。
 * 例如按 / 切分 b:a\/b/d:1，得到 b:a\/b 和 d:1 两段。
 */
export function splitUnescaped(value: string, delimiter: string) {
  const parts: string[] = [];
  let start = 0;
  let escaped = false;

  for (let index = 0; index < value.length; index += 1) {
    const character = value[index];
    if (escaped) {
      // 前一个反斜杠让当前字符按普通字符处理，即使它也是分隔符。
      escaped = false;
    } else if (character === "\\") {
      escaped = true;
    } else if (character === delimiter) {
      parts.push(value.slice(start, index));
      start = index + 1;
    }
  }

  parts.push(value.slice(start));
  return parts;
}

/**
 * 先按 / 拆分路径，再按 : 拆出每段的命令名和参数，由回调决定保留哪些段。
 * 例如 /h:name:value 的第一段为空，所以 h 的 index 是 1，args 是 ["name", "value"]。
 */
export function parseCommand<T>(path: string, callback: CommandHandler<T[]>) {
  return splitUnescaped(path, "/").reduce((result, chunk, index) => {
    const [cmd, ...args] = splitUnescaped(chunk, ":") || [];
    return callback(result, cmd, args, index);
  }, [] as T[]);
}
