import { useEffect, useEffectEvent } from "react";
import { useFormContext, useWatch } from "react-hook-form";
import type { KeyValueItem } from "@/components/key-value-editor";
import { decodeUrl, encodeUrl, parseUrl, updateUrl } from "@/utils/url";
import type { HttpFormValues } from "./request-init";

function getActiveParamsToString(params: KeyValueItem[]) {
  const search = new URLSearchParams();
  for (const { active, key, value } of params) {
    if (active !== false && (key !== undefined || value !== undefined)) search.append(key ?? "", value ?? "");
  }
  return search.toString();
}

export function useRequestParams() {
  const { control, setValue } = useFormContext<HttpFormValues>();
  const [url, params = []] = useWatch({ control, name: ["url", "params"] });
  const parsed = parseUrl(url);
  const search = parsed?.searchParams.toString();

  function writeUrl(next: string | null) {
    if (next !== null && next !== url) setValue("url", next, { shouldDirty: true });
  }

  // 只在查询串变化时读取 URL，保留编辑器里未勾选的行。
  const readParams = useEffectEvent(() => {
    if (!parsed || search === getActiveParamsToString(params)) return;
    setValue(
      "params",
      Array.from(parsed.searchParams, ([key, value]) => ({ key, value, active: true })),
    );
  });
  useEffect(() => {
    readParams();
  }, [search]);

  function updateParams(items: KeyValueItem[]) {
    setValue("params", items, { shouldDirty: true });
    const nextSearch = getActiveParamsToString(items);
    if (nextSearch !== search) writeUrl(updateUrl(url, { search: nextSearch }));
  }

  return {
    path: decodeUrl(parsed?.pathname ?? ""),
    params,
    updateParams,
    updatePath: (path: string) => writeUrl(updateUrl(url, { pathname: encodeUrl(path) })),
  };
}
