import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useFormContext, useWatch } from "react-hook-form";
import { useUnmount } from "react-use";
import { Send, Square } from "lucide-react";
import { Button } from "@/components/ui/button";
import { InputField, SelectField } from "@/components/field";
import { toast } from "@/components/ui/toast";
import type { HttpFormValues } from "./fetch-config";

const methods = ["Get", "Post", "Put", "Patch", "Delete", "Options", "Head", "WebSocket"].map((value) => ({ value, label: value }));

type RequestHeaderProps = {
  onSend: (values: HttpFormValues, signal: AbortSignal) => Promise<void>;
  onComplete?: () => void;
};

export default function RequestHeader({ onSend, onComplete }: RequestHeaderProps) {
  const { t } = useTranslation();
  const { control, handleSubmit } = useFormContext<HttpFormValues>();
  const isSocket = useWatch({ control, name: "method" }) === "WebSocket";
  const [controller, setController] = useState<AbortController | null>(null);

  useUnmount(() => controller?.abort());

  const send = handleSubmit(async (values) => {
    const request = new AbortController();
    setController(request);
    try {
      await onSend(values, request.signal);
    } catch (error) {
      if (request.signal.aborted) return;
      toast.add({
        title: t("client.request.requestFailed"),
        description: error instanceof Error ? error.message : t("client.request.requestFailedFallback"),
        type: "error",
      });
    } finally {
      setController(null);
      onComplete?.();
    }
  });

  return (
    <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
      <SelectField
        name="method"
        defaultValue="Get"
        options={methods}
        disabled={!!controller}
        className="w-30! shrink-0 rounded-lg font-mono text-xs font-medium"
      />
      <div className="min-w-0 flex-1">
        <InputField name="url" className="rounded-lg font-mono text-xs" />
      </div>
      <Button type="button" variant={controller ? "secondary" : "default"} onClick={controller ? () => controller.abort() : send}>
        {controller ? <Square /> : <Send />}
        {isSocket
          ? controller
            ? t("client.request.disconnect")
            : t("client.request.connect")
          : controller
            ? t("client.request.cancel")
            : t("common.actions.send")}
      </Button>
    </header>
  );
}
