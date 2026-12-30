import { Plus, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import AsyncButton from "@/components/async-button";
import { toast } from "@/components/ui/toast";
import showDialog from "@/utils/show-dialog";
import { api } from "@/lib/api";
import { useAppConfig, useAppPrefixList, type Prefix } from "@/hooks/use-app";

export default function Prefixes() {
  const { t } = useTranslation();
  const { data: config } = useAppConfig();
  const { data, error, isLoading, mutate } = useAppPrefixList();

  const openPrefixDialog = (prefix?: string) =>
    showDialog({
      title: prefix ? t("library.prefixes.deleteDialogTitle") : t("library.prefixes.newDialogTitle"),
      description: prefix ? t("library.prefixes.deleteDialogDescription", { prefix }) : t("library.prefixes.newDialogDescription"),
      render: ({ hide }) => (
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => hide()}>
            {t("common.actions.cancel")}
          </Button>
          <AsyncButton
            variant={prefix ? "destructive" : "default"}
            onClick={async () => {
              try {
                if (prefix) {
                  await api(`/prefix/${encodeURIComponent(prefix)}`, { method: "DELETE" });
                  toast.add({ title: t("library.prefixes.deleted"), description: prefix, type: "success" });
                } else {
                  const { prefix } = await api<Prefix>("/prefix", { method: "POST" });
                  toast.add({ title: t("library.prefixes.created"), description: prefix, type: "success" });
                }
              } catch (error) {
                toast.add({
                  title: prefix ? t("library.prefixes.deleteFailed") : t("library.prefixes.createFailed"),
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
            {prefix ? t("common.actions.delete") : t("common.actions.create")}
          </AsyncButton>
        </div>
      ),
    });

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">
          {t("library.prefixes.title")}{" "}
          {data && config && (
            <span className="text-sm font-normal text-muted-foreground tabular-nums">
              ({data.length}/{config.prefix.max})
            </span>
          )}
        </h2>
        <Button variant="outline" size="sm" onClick={() => void openPrefixDialog()} className="cursor-pointer">
          <Plus />
          {t("common.actions.new")}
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
              className="relative cursor-pointer text-muted-foreground hover:text-destructive group-has-[a:hover]/badge:text-primary-foreground"
              onClick={() => void openPrefixDialog(prefix)}
            >
              <X />
            </Button>
          </Badge>
        ))}
        {!data?.length && (
          <p className="text-sm text-muted-foreground">
            {error ? t("library.prefixes.loadError") : isLoading ? t("library.prefixes.loading") : t("library.prefixes.empty")}
          </p>
        )}
      </div>
    </section>
  );
}
