import { Link } from "react-router";
import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import ScriptCard from "@/components/script-card";
import { useAppConfig, useAppScriptList } from "@/hooks/use-app";

export default function Scripts() {
  const { data: config } = useAppConfig();
  const { data, error, isLoading } = useAppScriptList();

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">
          Scripts{" "}
          {data && config && (
            <span className="text-sm font-normal text-muted-foreground tabular-nums">
              ({data.length}/{config.script.max})
            </span>
          )}
        </h2>
        <Button variant="outline" size="sm" nativeButton={false} render={<Link to="/script/new" />} className="cursor-pointer">
          <Plus />
          New
        </Button>
      </div>
      <div className="flex flex-wrap gap-2">
        {data?.map((script) => (
          <ScriptCard key={script.id} com={Link} to={`/script/${script.id}`} {...script} />
        ))}
        {!data?.length && <p className="text-sm text-muted-foreground">{error ? "Failed to load scripts" : isLoading ? "Loading…" : "No scripts"}</p>}
      </div>
    </section>
  );
}
