
export type CommandHandler<T> = (result: T, command: string, args: string[], index: number) => T;

export function splitUnescaped(value: string, delimiter: string) {
  const parts: string[] = [];
  let start = 0;
  let escaped = false;

  for (let index = 0; index < value.length; index += 1) {
    const character = value[index];
    if (escaped) {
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

export function parseCommand<T>(path: string, callback: CommandHandler<T[]>) {
  return splitUnescaped(path, "/").reduce((result, chunk, index) => {
    const [cmd, ...args] = splitUnescaped(chunk, ":") || [];
    return callback(result, cmd, args, index);
  }, [] as T[]);
}
