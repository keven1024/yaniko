import { useState } from "react";
import useSWR from "swr";
import type { RequestLog } from "@/components/log/detail";

async function fetchLogs(url: string) {
  const response = await fetch(url);
  const result = (await response.json()) as {
    success: boolean;
    data: {
      data: RequestLog[];
      page: { total: number; offset: number; limit: number };
    };
    msg?: string;
  };
  if (!response.ok || !result.success) throw new Error(result.msg ?? "Failed to load request logs");
  return result.data;
}

export function useLogLists(query: string, pageSize: number) {
  const url = `/log?${query}&limit=${pageSize}`;
  const [{ pageIndex, key }, setPage] = useState({ pageIndex: 0, key: url });
  if (key !== url) setPage({ pageIndex: 0, key: url });

  const { data, isLoading, mutate, error } = useSWR(`${url}&offset=${pageIndex * pageSize}`, fetchLogs);
  return {
    ...data,
    isLoading,
    mutate,
    error,
    pageIndex,
    pageSize,
    setPage: (pageIndex: number) => setPage({ pageIndex, key }),
  };
}
