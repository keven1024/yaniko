import useSWR, { type SWRConfiguration } from "swr";
import useSWRImmutable from "swr/immutable";
import { api } from "@/lib/api";

type AppConfig = {
  log: { expiration: number | null };
  prefix: { expiration: number | null; max: number };
  script: { expiration: number | null; max: number };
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
