import { useMonaco } from "@monaco-editor/react";
import { useEffect, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { cn } from "cn";
import { useForm, useFormState } from "react-hook-form";
import { Link } from "react-router";
import { ArrowLeft, Save, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import FormButton from "@/components/field/form-button";
import { InputField, MonacoField } from "@/components/field";
import { toast } from "@/components/ui/toast";
import HookForm from "@/components/field/hook-form";
import RequestHeader from "@/components/http/request-header";
import type { HttpFormValues } from "@/components/http/fetch-config";
import RequestTabs from "@/components/http/request-tabs";
import { useAppScriptList, type Script } from "@/hooks/use-app";
import ResponseTabs from "@/components/http/response-tabs";
import { useRequest } from "@/components/http/use-request";
import { useRequestLogs } from "@/components/http/use-request-logs";

type ScriptFormValues = HttpFormValues & { name: string; source: string };

type ScriptFormProps = {
  children?: ReactNode;
  onDelete?: () => void;
  defaultValues?: Partial<ScriptFormValues>;
  onSave: (changes: Pick<Script, "name" | "source">) => Promise<void>;
};

export default function ScriptForm({ children, defaultValues, onSave, ...props }: ScriptFormProps) {
  const { t } = useTranslation();
  const { mutate } = useAppScriptList({ revalidateOnMount: false, revalidateOnFocus: false, revalidateOnReconnect: false });
  const { name = "", source = "" } = defaultValues ?? {};
  const form = useForm<ScriptFormValues>({
    defaultValues: { url: "", method: "Get", ...defaultValues, name, source },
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
      toast.add({ title: t("script.form.saveFailed"), description: String(error), type: "error" });
      return false;
    }
  }

  return (
    <HookForm form={form}>
      <div className={cn("grid min-w-0 flex-1 grid-cols-1", children ? "lg:grid-cols-[1fr_20rem]" : "lg:grid-cols-2")}>
        <ScriptEditor
          {...props}
          action={children ? "Create" : "Save"}
          onSave={async () => {
            if (await save()) toast.add({ title: t("script.form.saved"), type: "success" });
          }}
        />
        {children ?? <ScriptRequest onBeforeSend={save} />}
      </div>
    </HookForm>
  );
}

function ScriptRequest({ onBeforeSend }: { onBeforeSend: () => Promise<boolean> }) {
  const { result, send, sendMessage } = useRequest();
  const { onComplete, ...props } = useRequestLogs();

  return (
    <main className="grid h-svh min-w-0 grid-rows-[auto_1fr_1fr]">
      <RequestHeader
        onComplete={onComplete}
        onSend={async (values, signal) => {
          if (await onBeforeSend()) await send(values, signal);
        }}
      />
      <section className="min-w-0 overflow-auto">
        <RequestTabs onSendMessage={sendMessage} />
      </section>
      <section className="grid min-h-0 min-w-0 grid-rows-1 overflow-auto border-t">
        <ResponseTabs result={result} {...props} />
      </section>
    </main>
  );
}

type ScriptEditorProps = Pick<ScriptFormProps, "onDelete"> & {
  action: "Create" | "Save";
  onSave: () => Promise<void>;
};

function ScriptEditor({ action, onDelete, onSave }: ScriptEditorProps) {
  const { t } = useTranslation();
  const { dirtyFields } = useFormState<ScriptFormValues>({ name: ["name", "source"] });
  const monaco = useMonaco();

  useEffect(() => {
    if (!monaco) return;
    const lib = monaco.typescript.javascriptDefaults.addExtraLib(
      `
        /** ${t("script.functions.sleep")} */
        declare function sleep(ms: number): Promise<void>;

        /** ${t("script.functions.cmd")} */
        declare function cmd(path: string): [name: string, args: string[]][];
      `,
      "file:///script.d.ts",
    );
    return () => lib.dispose();
  }, [monaco, t]);

  return (
    <section className="flex h-[60svh] min-w-0 flex-col border-b lg:h-svh lg:border-r lg:border-b-0">
      <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
        <Link to="/library" className="p-1 text-muted-foreground hover:text-foreground">
          <ArrowLeft className="size-4" />
        </Link>
        <div className="min-w-0 flex-1">
          <InputField name="name" placeholder={t("script.form.namePlaceholder")} />
        </div>
        <FormButton disabled={action === "Save" && !dirtyFields.name && !dirtyFields.source} onClick={onSave}>
          <Save /> {t(action === "Create" ? "script.form.create" : "script.form.save")}
        </FormButton>
        {onDelete && (
          <Button type="button" variant="destructive" onClick={onDelete}>
            <Trash2 /> {t("script.form.delete")}
          </Button>
        )}
      </header>
      <div className="min-h-0 flex-1 [&>div]:h-full">
        <MonacoField name="source" className="min-h-0 flex-1 rounded-none! border-0!" language="javascript" height="100%" />
      </div>
    </section>
  );
}
