import { useState } from "react";
import { useFormContext } from "react-hook-form";
import { Send, Square } from "lucide-react";
import { Button } from "@/components/ui/button";
import { InputField, SelectField } from "@/components/field";
import { toast } from "@/components/ui/toast";
import type { HttpFormValues } from "./request-init";

const methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"].map((value) => ({ value, label: value }));

type RequestHeaderProps = {
  onSend: (values: HttpFormValues, signal: AbortSignal) => Promise<void>;
  onComplete?: () => void;
};

export default function RequestHeader({ onSend, onComplete }: RequestHeaderProps) {
  const { handleSubmit } = useFormContext<HttpFormValues>();
  const [controller, setController] = useState<AbortController | null>(null);

  const send = handleSubmit(async (values) => {
    const request = new AbortController();
    setController(request);
    try {
      await onSend(values, request.signal);
    } catch (error) {
      if (request.signal.aborted) return;
      toast.add({
        title: "Request failed",
        description: error instanceof Error ? error.message : "The request could not be sent.",
        type: "error",
      });
    } finally {
      setController(null);
      onComplete?.();
    }
  });

  return (
    <header className="flex shrink-0 items-center gap-2 border-b px-3 py-2.5">
      <SelectField name="method" defaultValue="GET" options={methods} className="h-9! w-26! shrink-0 rounded-lg font-mono text-xs font-medium" />
      <div className="min-w-0 flex-1">
        <InputField name="url" className="h-9 rounded-lg font-mono text-xs" />
      </div>
      <Button
        type="button"
        size="lg"
        variant={controller ? "secondary" : "default"}
        onClick={controller ? () => controller.abort() : send}
        className={`w-25 rounded-lg ${controller ? "" : "bg-foreground text-background hover:bg-foreground/85"}`}
      >
        {controller ? <Square /> : <Send />}
        {controller ? "Cancel" : "Send"}
      </Button>
    </header>
  );
}
