type ApiOptions = { method?: string; body?: unknown };

export async function api<T = void>(url: string, { method, body }: ApiOptions = {}): Promise<T> {
  const response = await fetch(url, {
    method,
    headers: body === undefined ? undefined : { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const { success, data, msg } = await response.json();
  if (!response.ok || !success) throw new Error(msg ?? "Request failed");
  return data;
}
