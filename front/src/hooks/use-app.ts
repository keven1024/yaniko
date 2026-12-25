import { useState } from "react";
import type { RequestLog } from "@/components/log/detail";
import useSWR, { type SWRConfiguration } from "swr";
import useSWRImmutable from "swr/immutable";
import { api } from "@/lib/api";

export type ScriptExample = { name: string; source: string };

type AppConfig = {
  url: string;
  log: { expiration: number | null };
  prefix: { expiration: number | null; max: number };
  script: { expiration: number | null; max: number; examples: ScriptExample[] };
};

export type Prefix = { prefix: string };
export type Script = { id: string; name?: string | null; source: string };

export function useAppConfig() {
  return useSWRImmutable("/system/config", api<AppConfig>, { shouldRetryOnError: false });
}

export function useAppPrefixList() {
  const { data: config } = useAppConfig();
  return useSWR(config ? `/prefix?limit=${config.prefix.max}` : null, api<Prefix[]>);
}

export function useAppScriptList(options?: SWRConfiguration<Script[]>) {
  const { data: config } = useAppConfig();
  return useSWR(config ? `/script?limit=${config.script.max}` : null, api<Script[]>, options);
}

type LogPage = {
  data: RequestLog[];
  page: { total: number; offset: number; limit: number };
};

type LogListProps = {
  filter: URLSearchParams | null;
  pageSize: number;
  source?: string[];
};

export function useAppLogList({ filter, pageSize, source = ["session"] }: LogListProps) {
  const params = new URLSearchParams(filter ?? undefined);
  for (const value of source) params.append("source", value);
  const url = filter && `/log?${params}&limit=${pageSize}`;
  const [{ pageIndex, key }, setPage] = useState({ pageIndex: 0, key: url });
  if (key !== url) setPage({ pageIndex: 0, key: url });

  const { data, isLoading, mutate, error } = useSWR(url && `${url}&offset=${pageIndex * pageSize}`, api<LogPage>);
  return {
    ...data,
    isLoading,
    mutate,
    error,
    pageIndex,
    pageSize,
    setPage: (pageIndex: number) => setPage({ pageIndex, key: url }),
  };
}
