import { useState } from "react";
import type { RequestLog } from "@/components/log/detail";
import useSWR, { type SWRConfiguration } from "swr";
import useSWRImmutable from "swr/immutable";
import { api } from "@/lib/api";

export type ScriptExample = { name: string; source: string };

type AppConfig = {
  about: { content: Record<string, string>; email: string; name: string; url: string; avatar: string } | null;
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

type ChartPoint = {
  hour: number;
  protocol: Record<string, number>;
  outcome: Record<string, number>;
};

type BasicStat = {
  script: number;
  log: number;
  prefix: number;
  avg_duration: number | null;
  max_duration: number | null;
};

export function useAppBasicStat() {
  return useSWR("/system/basic", api<BasicStat>, { refreshInterval: 60_000 });
}

export function useAppChartStat(days: number) {
  return useSWR(
    ["/system/chart", days],
    async ([url, days]) => {
      const end = Date.now();
      return api<ChartPoint[]>(`${url}?start_time=${end - days * 86_400_000}&end_time=${end}`);
    },
    { refreshInterval: 60_000 },
  );
}
