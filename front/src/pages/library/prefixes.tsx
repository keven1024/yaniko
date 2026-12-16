import useSWR from "swr";
import { Plus, X } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import AsyncButton from "@/components/async-button";
import { toast } from "@/components/ui/toast";
import showDialog from "@/utils/show-dialog";
import { fetchList } from "./fetch-list";

type Prefix = { prefix: string };

export default function Prefixes() {
  const { data, error, isLoading, mutate } = useSWR("/prefix?limit=10", fetchList<Prefix>);

  const openPrefixDialog = (prefix?: string) =>
    showDialog({
      title: prefix ? "Delete prefix?" : "New prefix",
      description: prefix
        ? `Delete "${prefix}"? This action cannot be undone.`
        : "A prefix is the first path segment of your mock URL. It is generated automatically and can be shared.",
      render: ({ hide }) => (
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => hide()}>
            Cancel
          </Button>
          <AsyncButton
            variant={prefix ? "destructive" : "default"}
            onClick={async () => {
              try {
                const response = prefix
                  ? await fetch(`/prefix/${encodeURIComponent(prefix)}`, { method: "DELETE" })
                  : await fetch("/prefix", { method: "POST" });
                const { success, data, msg } = await response.json();
                if (!response.ok || !success) throw new Error(msg);
                toast.add({ title: prefix ? "Prefix deleted" : "Prefix created", description: prefix ?? data.prefix, type: "success" });
              } catch (error) {
                toast.add({
                  title: prefix ? "Failed to delete prefix" : "Failed to create prefix",
                  description: error instanceof Error ? error.message : undefined,
                  type: "error",
                });
                return;
              }
              hide();
              await mutate();
            }}
          >
            {prefix ? "Delete" : "Create"}
          </AsyncButton>
        </div>
      ),
    });

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">Prefixes</h2>
        <Button variant="outline" size="sm" onClick={() => void openPrefixDialog()} className="cursor-pointer">
          <Plus />
          New
        </Button>
      </div>
      <div className="flex flex-wrap gap-2">
        {data?.map(({ prefix }) => (
          <Badge key={prefix} variant="secondary" className="h-8 pr-1 pl-3 font-mono">
            {prefix}
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={`Delete prefix ${prefix}`}
              className="cursor-pointer text-muted-foreground hover:text-destructive"
              onClick={() => void openPrefixDialog(prefix)}
            >
              <X />
            </Button>
          </Badge>
        ))}
        {!data?.length && (
          <p className="text-sm text-muted-foreground">{error ? "Failed to load prefixes" : isLoading ? "Loading…" : "No prefixes"}</p>
        )}
      </div>
    </section>
  );
}
