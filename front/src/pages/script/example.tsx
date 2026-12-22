import { useFormContext } from "react-hook-form";
import { useAppConfig } from "@/hooks/use-app";
import ScriptCard from "@/components/script-card";

export default function Example() {
  const { setValue } = useFormContext<{ source: string }>();
  const { data: config } = useAppConfig();

  return (
    <main className="min-w-0 space-y-3 overflow-auto p-4 lg:h-svh">
      <h2 className="text-base font-semibold">Examples</h2>
      <p className="text-sm text-muted-foreground">Select an example to replace the code in the editor.</p>
      <div className="flex flex-wrap gap-2">
        {config?.script.examples.map(({ name, source }) => (
          <ScriptCard type="button" key={name} id={name} source={source} onClick={() => setValue("source", source, { shouldDirty: true })} />
        ))}
      </div>
    </main>
  );
}
