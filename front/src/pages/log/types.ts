export type RequestLog = {
  id: string;
  method: string;
  protocol: string;
  status: number;
  path: string;
  ip: string;
  payload: {
    header?: Record<string, string>;
    body?: { type?: string; content?: unknown } | null;
  } | null;
  created_at: number;
};
