import { useState } from "react";
import useSWR from "swr";
import type { RequestLog } from "./types";

async function fetchLogs(url: string) {
  const response = await fetch(url);
  const { success, data, page, msg } = (await response.json()) as {
    success: boolean;
    data: RequestLog[];
    page: { total: number; offset: number; limit: number };
    msg?: string;
  };
  if (!response.ok || !success) throw new Error(msg ?? "Failed to load request logs");
  return { logs: data, total: page.total };
}

export function useLogLists(query: string, pageSize: number) {
  const url = `/log?${query}&limit=${pageSize}`;
  const [{ pageIndex, key }, setPage] = useState({ pageIndex: 0, key: url });
  if (key !== url) setPage({ pageIndex: 0, key: url });

  const offset = pageIndex * pageSize;
  const { data, isLoading, error } = useSWR(`${url}&offset=${offset}`, fetchLogs);
  const { logs = [], total: rowCount = 0 } = data ?? {};
  return {
    logs,
    rowCount,
    isLoading,
    error,
    pageIndex,
    pageSize,
    offset,
    setPage: (pageIndex: number) => setPage({ pageIndex, key }),
  };
}
