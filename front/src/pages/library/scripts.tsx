import useSWR from "swr";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import { CodeBlockContent, CodeBlockLine } from "@/components/ui/code-block";
import { fetchList } from "./fetch-list";

type Script = { id: string; source: string };

export default function Scripts() {
  const { data, error, isLoading } = useSWR("/script?limit=20", fetchList<Script>);

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">Scripts</h2>
        <Button variant="outline" size="sm" onClick={() => void openScript()} className="cursor-pointer">
          <Plus />
          New
        </Button>
      </div>
      <div className="flex flex-wrap gap-2">
        {data?.map((script) => (
          <ScriptCard key={script.id} {...script} onClick={() => void openScript(script)} />
        ))}
        {!data?.length && <p className="text-sm text-muted-foreground">{error ? "Failed to load scripts" : isLoading ? "Loading…" : "No scripts"}</p>}
      </div>
    </section>
  );
}

function ScriptCard({ id, name, source, onClick }: Script & { onClick: () => void }) {
  const lines = useHighlightedCode(source, "js");

  return (
    <button
      type="button"
      onClick={onClick}
      className="group flex w-32 cursor-pointer flex-col gap-1 rounded-lg p-2 text-left transition-colors hover:bg-muted/50 focus-visible:ring-2 focus-visible:outline-none"
    >
      <CodeBlockContent
        wrap
        lineNumbers
        className="h-16 overflow-hidden rounded-md border p-1 text-[0.2rem] transition-colors group-hover:border-foreground/20"
      >
        {lines.map((line, index) => (
          <CodeBlockLine key={index} className="mx-0 px-0 before:min-w-2 in-data-numbered:gap-x-1">
            {line}
          </CodeBlockLine>
        ))}
      </CodeBlockContent>
      <div className="w-full truncate text-center text-xs transition-colors group-hover:text-foreground" title={id}>
        {name || id}
      </div>
    </button>
  );
}
