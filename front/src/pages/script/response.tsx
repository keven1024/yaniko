import type { ComponentProps } from "react";
import { Braces, List } from "lucide-react";
import prettyBytes from "pretty-bytes";
import prettyMilliseconds from "pretty-ms";
import Code from "@/components/code";
import { HeaderTable, StatusPill } from "@/components/log/detail";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { formatJson } from "@/utils/format";

export type ResponseResult = { status: number; headers: Headers; body: string; duration: number; size: number };

type ResponseProps = Omit<ComponentProps<"section">, "children"> & { result?: ResponseResult };

export default function Response({ result, ...props }: ResponseProps) {
  return (
    <section {...props}>
      <Tabs defaultValue="body" className="gap-0">
        <header className="flex min-h-10 flex-wrap items-center justify-between gap-2 border-b px-3 py-1">
          <TabsList aria-label="Response">
            <TabsTrigger value="body">
              <Braces aria-hidden />
              Body
            </TabsTrigger>
            <TabsTrigger value="header">
              <List aria-hidden />
              Header
            </TabsTrigger>
          </TabsList>
          {result && (
            <div className="ml-auto flex items-center gap-2 text-xs tabular-nums text-muted-foreground">
              <StatusPill status={result.status} /> ·
              <span>{prettyMilliseconds(result.duration, { millisecondsDecimalDigits: 2, unitCount: 1 })}</span> ·
              <span>{prettyBytes(result.size)}</span>
            </div>
          )}
        </header>
        {result ? (
          <>
            <TabsContent value="body" className="p-4">
              {result.body ? (
                <Code value={formatJson(result.body)} language="json" title="Response body" />
              ) : (
                <p className="text-muted-foreground">Empty response body</p>
              )}
            </TabsContent>
            <TabsContent value="header" className="p-4">
              <HeaderTable label="Response" headers={Array.from(result.headers)} />
            </TabsContent>
          </>
        ) : (
          <p className="p-4 text-xs text-muted-foreground">No response yet.</p>
        )}
      </Tabs>
    </section>
  );
}
