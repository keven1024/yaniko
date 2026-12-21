import { useEffect, useState } from "react";
import { useForm, useFormState } from "react-hook-form";
import { Link, useMatch } from "react-router";
import { ArrowLeft, Save } from "lucide-react";
import FormButton from "@/components/field/form-button";
import { InputField, MonacoField } from "@/components/field";
import { toast } from "@/components/ui/toast";
import HookForm from "@/components/field/hook-form";
import { formatJson } from "@/utils/format";
import { encodeUrl } from "@/utils/url";
import RequestHeader from "@/components/http/request-header";
import { requestInit, type HttpFormValues } from "@/components/http/request-init";
import RequestTabs from "@/components/http/request-tabs";
import { StatusPill } from "@/components/log/detail";
import { useAppScriptList, type Script } from "@/hooks/use-app";

type ScriptFormValues = HttpFormValues & { name: string; source: string };

type ScriptFormProps = {
  defaultValues?: Partial<ScriptFormValues>;
  onSave: (changes: Pick<Script, "name" | "source">) => Promise<void>;
};

export default function ScriptForm({ defaultValues, onSave }: ScriptFormProps) {
  const { mutate } = useAppScriptList({ revalidateOnMount: false, revalidateOnFocus: false, revalidateOnReconnect: false });
  const isNew = !!useMatch("/script/new");
  const { name = "", source = "" } = defaultValues ?? {};
  const form = useForm<ScriptFormValues>({
    defaultValues: { url: "", method: "GET", ...defaultValues, name, source },
  });
  const { getValues, resetField } = form;

  useEffect(() => {
    resetField("name", { defaultValue: name });
    resetField("source", { defaultValue: source });
  }, [name, source, resetField]);

  async function save() {
    try {
      const [name, source] = getValues(["name", "source"]);
      await onSave({ name: name.trim() || null, source });
      void mutate();
      return true;
    } catch (error) {
      toast.add({ title: "Failed to save script", description: String(error), type: "error" });
      return false;
    }
  }

  return (
    <HookForm form={form}>
      <div className="grid min-w-0 flex-1 grid-cols-1 lg:grid-cols-2">
        <ScriptEditor
          isNew={isNew}
          onSave={async () => {
            if (await save()) toast.add({ title: "Script saved", type: "success" });
          }}
        />
        <ScriptRequest isNew={isNew} onBeforeSend={async () => !isNew && save()} />
      </div>
    </HookForm>
  );
}

function ScriptRequest({ isNew, onBeforeSend }: { isNew: boolean; onBeforeSend: () => Promise<boolean> }) {
  const [result, setResult] = useState<{ status: number; headers: Headers; body: string }>();

  return (
    <main className="relative isolate min-w-0">
      <div inert={isNew} className="grid h-svh grid-rows-[auto_1fr_1fr]">
        <RequestHeader
          onSend={async (values, signal) => {
            if (!(await onBeforeSend())) return;
            setResult(undefined);
            const response = await fetch(encodeUrl(values.url), { ...requestInit(values), signal });
            setResult({ status: response.status, headers: response.headers, body: await response.text() });
          }}
        />
        <section className="min-w-0 overflow-auto">
          <RequestTabs />
        </section>
        <section className="min-w-0 overflow-auto border-t">
          <header className="flex h-10 items-center gap-2 border-b px-4 text-sm font-medium">
            Response
            {result && <StatusPill status={result.status} />}
          </header>
          {result ? (
            <div className="space-y-3 p-4 text-xs">
              <details>
                <summary className="cursor-pointer text-muted-foreground">Headers</summary>
                {Array.from(result.headers, ([key, value]) => (
                  <div key={key} className="mt-1 font-mono break-all">
                    {key}: {value}
                  </div>
                ))}
              </details>
              <pre className="break-words whitespace-pre-wrap">{formatJson(result.body) || "Empty response body"}</pre>
            </div>
          ) : (
            <p className="p-4 text-xs text-muted-foreground">No response yet.</p>
          )}
        </section>
      </div>
      {isNew && (
        <div className="absolute inset-0 z-10 grid place-items-center bg-background/70 p-4 text-center text-sm backdrop-blur-[2px]">
          Create the script to send requests.
        </div>
      )}
    </main>
  );
}

function ScriptEditor({ isNew, onSave }: { isNew: boolean; onSave: () => Promise<void> }) {
  const { dirtyFields } = useFormState<ScriptFormValues>({ name: ["name", "source"] });

  return (
    <section className="flex h-[60svh] min-w-0 flex-col border-b lg:h-svh lg:border-r lg:border-b-0">
      <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
        <Link to="/library" aria-label="Back to library" className="p-1 text-muted-foreground hover:text-foreground">
          <ArrowLeft className="size-4" />
        </Link>
        <div className="min-w-0 flex-1">
          <InputField name="name" aria-label="Script name" placeholder="Script name (optional)" />
        </div>
        <FormButton disabled={!isNew && !dirtyFields.name && !dirtyFields.source} onClick={onSave}>
          <Save /> {isNew ? "Create" : "Save"}
        </FormButton>
      </header>
      <div className="min-h-0 flex-1 [&>div]:h-full">
        <MonacoField name="source" className="min-h-0 flex-1 rounded-none! border-0!" language="javascript" height="100%" />
      </div>
    </section>
  );
}
