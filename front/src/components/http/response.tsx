import type { ComponentProps } from "react";
import { Braces, List } from "lucide-react";
import prettyBytes from "pretty-bytes";
import prettyMilliseconds from "pretty-ms";
import Code from "@/components/code";
import { SelectControl } from "@/components/field";
import { HeaderTable, StatusPill } from "@/components/log/detail";
import { SelectItem, SelectValue } from "@/components/ui/select";
import { formatJson } from "@/utils/format";
import type { ResponseResult } from "./use-request";

type ResponseProps = { result?: ResponseResult; view: string };

function ViewLabel({ value }: { value: string }) {
  const Com = value === "Body" ? Braces : List;

  return (
    <>
      <Com className="self-center" aria-hidden />
      {value}
    </>
  );
}

function ViewItem({ value, ...props }: ComponentProps<typeof SelectItem>) {
  return (
    <SelectItem value={value} {...props}>
      <ViewLabel value={value} />
    </SelectItem>
  );
}

type ResponseHeaderProps = Pick<ResponseProps, "result"> & Required<Pick<ComponentProps<typeof SelectControl>, "value" | "onChange">>;

export function ResponseHeader({ result, ...props }: ResponseHeaderProps) {
  return (
    <div className="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-2">
      <SelectControl aria-label="Response view" options={[{ value: "Body" }, { value: "Header" }]} component={ViewItem} {...props}>
        {({ value }) => (
          <SelectValue>
            <ViewLabel value={value} />
          </SelectValue>
        )}
      </SelectControl>
      {result && (
        <div className="flex items-center gap-2 text-xs tabular-nums text-muted-foreground">
          <StatusPill status={result.status} /> ·<span>{prettyMilliseconds(result.duration, { millisecondsDecimalDigits: 2, unitCount: 1 })}</span> ·
          <span>{prettyBytes(result.size)}</span>
        </div>
      )}
    </div>
  );
}

export function Response({ result, view }: ResponseProps) {
  return (
    <div className="p-4">
      {!result ? (
        <p className="text-xs text-muted-foreground">No response yet.</p>
      ) : view === "Header" ? (
        <HeaderTable label="Response" headers={Array.from(result.headers)} />
      ) : result.body ? (
        <Code value={formatJson(result.body)} language="json" title="Response body" />
      ) : (
        <p className="text-muted-foreground">Empty response body</p>
      )}
    </div>
  );
}
