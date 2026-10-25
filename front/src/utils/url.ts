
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
