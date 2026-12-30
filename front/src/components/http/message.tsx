import { Send } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useFormContext, useWatch } from "react-hook-form";
import { CommandView } from "@/components/command-view";
import { TextareaField } from "@/components/field";
import { Button } from "@/components/ui/button";
import { useCmdOptions } from "./command-options";
import type { HttpFormValues } from "./fetch-config";

export default function Message({ onSend }: { onSend?: (message: string) => void }) {
  const { t } = useTranslation();
  const cmdOptions = useCmdOptions();
  const messageOptions = cmdOptions.filter(({ label }) => ["body", "delay", "abort", "script"].includes(label));
  const { control, setValue } = useFormContext<HttpFormValues>();
  const message = useWatch({ control, name: "message" }) ?? "";

  return (
    <>
      <div className="mb-4 flex flex-col gap-2">
        <TextareaField
          name="message"
          defaultValue=""
          className="max-h-60 font-mono"
          placeholder={t("client.request.message.placeholder")}
          spellCheck={false}
        />
        <Button type="button" className="self-end" disabled={!onSend} onClick={() => onSend?.(message)}>
          <Send /> {t("common.actions.send")}
        </Button>
      </div>
      <CommandView value={message} onChange={(value) => setValue("message", value, { shouldDirty: true })} options={messageOptions} />
    </>
  );
}
