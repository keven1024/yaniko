import { useFormContext } from "react-hook-form";
import { useAppScriptList } from "@/hooks/use-app";
import ScriptCard from "@/components/script-card";
import { examples } from "./examples";

export default function Example() {
  const { setValue } = useFormContext<{ source: string }>();
  const { data = [] } = useAppScriptList();

  return (
    <main className="min-w-0 space-y-3 overflow-auto p-4 lg:h-svh">
      <h2 className="text-base font-semibold">Examples</h2>
      <p className="text-sm text-muted-foreground">Select an example or saved script to replace the code in the editor.</p>
      <div className="flex flex-wrap gap-2">
        {[...examples, ...data].map((script) => (
          <ScriptCard type="button" key={script.id} {...script} onClick={() => setValue("source", script.source, { shouldDirty: true })} />
        ))}
      </div>
    </main>
  );
}
