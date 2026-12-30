import { Plus, X } from "lucide-react";
import { Link } from "react-router";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import AsyncButton from "@/components/async-button";
import { toast } from "@/components/ui/toast";
import showDialog from "@/utils/show-dialog";
import { api } from "@/lib/api";
import { useAppConfig, useAppPrefixList, type Prefix } from "@/hooks/use-app";

export default function Prefixes() {
  const { data: config } = useAppConfig();
  const { data, error, isLoading, mutate } = useAppPrefixList();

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
                if (prefix) {
                  await api(`/prefix/${encodeURIComponent(prefix)}`, { method: "DELETE" });
                  toast.add({ title: "Prefix deleted", description: prefix, type: "success" });
                } else {
                  const { prefix } = await api<Prefix>("/prefix", { method: "POST" });
                  toast.add({ title: "Prefix created", description: prefix, type: "success" });
                }
              } catch (error) {
                toast.add({
                  title: prefix ? "Failed to delete prefix" : "Failed to create prefix",
                  description: error instanceof Error ? error.message : undefined,
                  type: "error",
                });
                return;
              } finally {
                hide();
              }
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
        <h2 className="text-base font-semibold">
          Prefixes{" "}
          {data && config && (
            <span className="text-sm font-normal text-muted-foreground tabular-nums">
              ({data.length}/{config.prefix.max})
            </span>
          )}
        </h2>
        <Button variant="outline" size="sm" onClick={() => void openPrefixDialog()} className="cursor-pointer">
          <Plus />
          New
        </Button>
      </div>
      <div className="flex flex-wrap gap-2">
        {data?.map(({ prefix }) => (
          <Badge
            key={prefix}
            variant="secondary"
            className="relative h-8 pr-1 pl-3 font-mono has-[a:hover]:bg-primary has-[a:hover]:text-primary-foreground"
          >
            <Link
              to={`/client?url=${encodeURIComponent(`${(config?.url || location.origin).replace(/\/+$/, "")}/${prefix}/`)}`}
              className="after:absolute after:inset-0"
            >
              {prefix}
            </Link>
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={`Delete prefix ${prefix}`}
              className="relative cursor-pointer text-muted-foreground hover:text-destructive group-has-[a:hover]/badge:text-primary-foreground"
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
