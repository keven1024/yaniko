import { ArrowLeft, RefreshCw, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link, useNavigate, useParams } from "react-router";
import useSWR from "swr";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Spinner } from "@/components/ui/spinner";
import AsyncButton from "@/components/async-button";
import { toast } from "@/components/ui/toast";
import showDialog from "@/utils/show-dialog";
import { useAppScriptList, type Script } from "@/hooks/use-app";
import ScriptForm from "./form";
import { api } from "@/lib/api";

export default function ScriptDetail() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { mutate } = useAppScriptList({ revalidateOnMount: false });
  const { id } = useParams();
  const url = `/script/${encodeURIComponent(id!)}`;
  const {
    data,
    error,
    isValidating,
    mutate: refresh,
  } = useSWR(url, api<Script>, {
    revalidateOnFocus: false,
    revalidateOnReconnect: false,
  });

  if (!data && !error) {
    return (
      <main className="flex flex-1 items-center justify-center gap-2 text-sm text-muted-foreground">
        <Spinner /> {t("script.detail.loading")}
      </main>
    );
  }

  if (!data) {
    return (
      <main className="flex min-w-0 flex-1">
        <Empty className="gap-6">
          <EmptyHeader className="gap-2">
            <EmptyMedia aria-hidden className="text-muted-foreground">
              <TriangleAlert className="size-10" />
            </EmptyMedia>
            <EmptyTitle className="text-xl font-semibold">{t("script.detail.loadError")}</EmptyTitle>
            <EmptyDescription className="text-sm leading-6">{error.message || t("script.detail.tryAgain")}</EmptyDescription>
          </EmptyHeader>
          <div className="flex flex-wrap justify-center gap-2">
            <Button nativeButton={false} render={<Link to="/library" />}>
              <ArrowLeft /> {t("script.detail.backToLibrary")}
            </Button>
            <Button variant="outline" disabled={isValidating} onClick={() => void refresh()}>
              <RefreshCw className={isValidating ? "animate-spin" : ""} /> {t("script.detail.retry")}
            </Button>
          </div>
        </Empty>
      </main>
    );
  }

  const openDeleteDialog = () =>
    showDialog({
      title: t("script.detail.deleteTitle"),
      description: t("script.detail.deleteDescription", { name: data.name || data.id }),
      render: ({ hide }) => (
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => hide()}>
            {t("common.actions.cancel")}
          </Button>
          <AsyncButton
            variant="destructive"
            onClick={async () => {
              try {
                await api(url, { method: "DELETE" });
                toast.add({ title: t("script.detail.deleted"), description: data.name || data.id, type: "success" });
              } catch (error) {
                toast.add({
                  title: t("script.detail.deleteFailed"),
                  description: error instanceof Error ? error.message : undefined,
                  type: "error",
                });
                return;
              }
              hide();
              void mutate((scripts) => scripts?.filter(({ id }) => id !== data.id), false);
              await navigate("/library", { replace: true });
            }}
          >
            {t("common.actions.delete")}
          </AsyncButton>
        </div>
      ),
    });

  return (
    <ScriptForm
      key={data.id}
      onDelete={() => void openDeleteDialog()}
      defaultValues={{ url: `${location.origin}/s:${data.id}`, name: data.name ?? "", source: data.source }}
      onSave={async (changes) => {
        await api(url, { method: "PUT", body: changes });
        await refresh({ ...data, ...changes }, false);
      }}
    />
  );
}
