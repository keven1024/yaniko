import useSWR from "swr";
import { Badge } from "@/components/ui/badge";
import { fetchList } from "./fetch-list";

export default function Prefixes() {
  const { data, error, isLoading } = useSWR("/prefix?limit=10", fetchList<{ prefix: string }>);

  return (
    <section className="space-y-3">
      <h2 className="text-base font-semibold">Prefixes</h2>
      <div className="flex flex-wrap gap-2">
        {data?.map(({ prefix }) => (
          <Badge key={prefix} variant="secondary" className="h-8 px-3 font-mono">
            {prefix}
          </Badge>
        ))}
        {!data?.length && (
          <p className="text-sm text-muted-foreground">
            {error ? "Failed to load prefixes" : isLoading ? "Loading…" : "No prefixes"}
          </p>
        )}
      </div>
    </section>
  );
}
