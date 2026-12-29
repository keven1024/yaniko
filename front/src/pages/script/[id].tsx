import { ArrowLeft, RefreshCw, TriangleAlert } from "lucide-react";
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
        <Spinner /> Loading script…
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
            <EmptyTitle className="text-xl font-semibold">Couldn’t load script</EmptyTitle>
            <EmptyDescription className="text-sm leading-6">{error.message || "Please try again."}</EmptyDescription>
          </EmptyHeader>
          <div className="flex flex-wrap justify-center gap-2">
            <Button nativeButton={false} render={<Link to="/library" />}>
              <ArrowLeft /> Back to library
            </Button>
            <Button variant="outline" disabled={isValidating} onClick={() => void refresh()}>
              <RefreshCw className={isValidating ? "animate-spin" : ""} /> Retry
            </Button>
          </div>
        </Empty>
      </main>
    );
  }

  const openDeleteDialog = () =>
    showDialog({
      title: "Delete script?",
      description: `Delete "${data.name || data.id}"? This action cannot be undone.`,
      render: ({ hide }) => (
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => hide()}>
            Cancel
          </Button>
          <AsyncButton
            variant="destructive"
            onClick={async () => {
              try {
                await api(url, { method: "DELETE" });
                toast.add({ title: "Script deleted", description: data.name || data.id, type: "success" });
              } catch (error) {
                toast.add({
                  title: "Failed to delete script",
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
            Delete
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
