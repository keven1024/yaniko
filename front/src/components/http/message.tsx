import { Send } from "lucide-react";
import { useFormContext, useWatch } from "react-hook-form";
import { CommandView } from "@/components/command-view";
import { TextareaField } from "@/components/field";
import { Button } from "@/components/ui/button";
import { cmdOptions } from "./command-options";
import type { HttpFormValues } from "./fetch-config";

const messageOptions = cmdOptions.filter(({ label }) => ["body", "delay", "abort", "script"].includes(label));

export default function Message({ onSend }: { onSend?: (message: string) => void }) {
  const { control, setValue } = useFormContext<HttpFormValues>();
  const message = useWatch({ control, name: "message" }) ?? "";

  return (
    <>
      <div className="mb-4 flex flex-col gap-2">
        <TextareaField
          name="message"
          defaultValue=""
          aria-label="WebSocket message"
          className="max-h-60 font-mono"
          placeholder="Enter a message or /b:hello"
          spellCheck={false}
        />
        <Button type="button" className="self-end" disabled={!onSend} onClick={() => onSend?.(message)}>
          <Send /> Send
        </Button>
      </div>
      <CommandView value={message} onChange={(value) => setValue("message", value, { shouldDirty: true })} options={messageOptions} />
    </>
  );
}
