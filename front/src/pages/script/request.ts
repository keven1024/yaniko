export async function requestScript(url: string, options?: RequestInit) {
  const response = await fetch(url, options);
  const { success, data, msg } = await response.json();
  if (!response.ok || !success) throw new Error(msg ?? "Script request failed");
  return data;
}
