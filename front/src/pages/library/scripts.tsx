import { Link } from "react-router";
import { useTranslation } from "react-i18next";
import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import ScriptPreview from "@/components/script-preview";
import { useAppConfig, useAppScriptList, type Script } from "@/hooks/use-app";

function ScriptCard({ id, name, source }: Script) {
  return (
    <Link
      to={`/script/${id}`}
      className="group flex w-32 cursor-pointer flex-col gap-1 rounded-lg p-2 text-left transition-colors hover:bg-muted/50 focus-visible:ring-2 focus-visible:outline-none"
    >
      <ScriptPreview source={source} />
      <div className="w-full truncate text-center text-xs transition-colors group-hover:text-foreground" title={id}>
        {name || id}
      </div>
    </Link>
  );
}

export default function Scripts() {
  const { t } = useTranslation();
  const { data: config } = useAppConfig();
  const { data, error, isLoading } = useAppScriptList();

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-base font-semibold">
          {t("library.scripts.title")}{" "}
          {data && config && (
            <span className="text-sm font-normal text-muted-foreground tabular-nums">
              ({data.length}/{config.script.max})
            </span>
          )}
        </h2>
        <Button variant="outline" size="sm" nativeButton={false} render={<Link to="/script/new" />} className="cursor-pointer">
          <Plus />
          {t("common.actions.new")}
        </Button>
      </div>
      <div className="flex flex-wrap gap-2">
        {data?.map((script) => (
          <ScriptCard key={script.id} {...script} />
        ))}
        {!data?.length && (
          <p className="text-sm text-muted-foreground">
            {error ? t("library.scripts.loadError") : isLoading ? t("library.scripts.loading") : t("library.scripts.empty")}
          </p>
        )}
      </div>
    </section>
  );
}
