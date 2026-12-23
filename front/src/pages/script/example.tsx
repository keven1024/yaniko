import { useFormContext } from "react-hook-form";
import { useAppConfig } from "@/hooks/use-app";
import ScriptPreview from "@/components/script-preview";

function ScriptCardItem({ name, source }: { name: string; source: string }) {
  const { setValue } = useFormContext<{ source: string }>();

  return (
    <button
      type="button"
      aria-label={name}
      className="group flex cursor-pointer items-center gap-2 rounded-lg p-2 text-left text-sm transition-colors hover:bg-muted/50 focus-visible:ring-2"
      onClick={() => setValue("source", source, { shouldDirty: true })}
    >
      <div className="w-28 shrink-0">
        <ScriptPreview source={source} className="h-10" />
      </div>
      <span className="flex-wrap text-xs py-2" title={name}>
        {name}
      </span>
    </button>
  );
}

export default function ExampleScriptList() {
  const { data: config } = useAppConfig();

  return (
    <main className="min-w-0 space-y-3 overflow-auto p-4 lg:h-svh">
      <h2 className="text-base font-semibold">Examples</h2>
      <p className="text-sm text-muted-foreground">Select an example to replace the code in the editor.</p>
      <div className="flex flex-col gap-2">
        {config?.script.examples.map((example) => (
          <ScriptCardItem key={example.name} {...example} />
        ))}
      </div>
    </main>
  );
}
