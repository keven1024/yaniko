export type LogMessage = {
  header?: Record<string, string>;
  body?: { type?: string; content?: unknown } | null;
};

export type RequestLog = {
  id: string;
  method: string;
  protocol: string;
  duration: number | null;
  outcome: "completed" | "aborted" | "failed" | null;
  status: number;
  path: string;
  ip: string;
  payload: { request: LogMessage; respond: LogMessage } | null;
  created_at: number;
};
