// 浏览器的path会自动把\转换成/
export function encodeUrl(path: string) {
  return path.replaceAll("\\", "%5C");
}

export function decodeUrl(path: string) {
  try {
    return decodeURIComponent(path);
  } catch {
    return path;
  }
}

export function parseUrl(url: string) {
  try {
    return new URL(encodeUrl(url));
  } catch {
    return null;
  }
}

export function updateUrl(url: string, changes: Partial<Pick<URL, "pathname" | "search">>) {
  const next = parseUrl(url);
  if (!next) return null;
  Object.assign(next, changes);
  // 只还原命令转义符，避免将参数中的 %26、%23 解码为 URL 分隔符。
  return next.href.replaceAll("%5C", "\\");
}
