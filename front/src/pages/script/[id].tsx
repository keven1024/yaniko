import { ArrowLeft, RefreshCw, TriangleAlert } from "lucide-react";
import { Link, useParams } from "react-router";
import useSWR, { mutate } from "swr";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Spinner } from "@/components/ui/spinner";
import type { Script } from "../library/scripts";
import ScriptForm from "./form";
import { requestScript } from "./request";

export default function ScriptDetail() {
  const { id } = useParams();
  const url = `/script/${encodeURIComponent(id!)}`;
  const {
    data,
    error,
    isValidating,
    mutate: refresh,
  } = useSWR<Script>(url, requestScript, {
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

  return (
    <ScriptForm
      key={data.id}
      defaultValues={{ url: `${location.origin}/s:${data.id}`, name: data.name ?? "", source: data.source }}
      onSave={async (changes) => {
        await requestScript(url, {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(changes),
        });
        await refresh({ ...data, ...changes }, false);
        void mutate("/script?limit=20");
      }}
    />
  );
}
