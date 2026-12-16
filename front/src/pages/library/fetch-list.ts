export async function fetchList<T>(url: string): Promise<T[]> {
  const response = await fetch(url);
  const { success, data, msg } = await response.json();
  if (!response.ok || !success) throw new Error(msg ?? "Failed to load list");
  return data;
}
