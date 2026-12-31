import { useFormContext, useWatch } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { InputField, KeyValueField, MonacoField, SelectField } from "@/components/field";
import type { KeyValueItem } from "@/components/key-value-editor";

const modes = ["none", "formdata", "urlencoded", "raw", "binary"] as const;

function useBodyModes() {
  const { t } = useTranslation();
  return modes.map((value) => ({ value, label: t(`client.request.body.modes.${value}`) }));
}

const languages = ["text", "json", "html", "xml", "javascript"] as const;

export type RequestBodyValues = {
  type: (typeof modes)[number];
  language: (typeof languages)[number];
  formdata?: KeyValueItem[];
  urlencoded?: KeyValueItem[];
  raw?: string;
  binary?: File | null;
};

export default function RequestBody() {
  const modeOptions = useBodyModes();
  const { control } = useFormContext<{ body: RequestBodyValues }>();
  const [type, language] = useWatch({
    control,
    name: ["body.type", "body.language"],
  });

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap gap-2">
        <SelectField name="body.type" defaultValue="none" options={modeOptions} className="rounded-lg text-xs">
          {() => modeOptions.find(({ value }) => value === type)?.label}
        </SelectField>
        {type === "raw" && (
          <SelectField
            name="body.language"
            defaultValue="json"
            options={languages.map((value) => ({ value, label: value }))}
            className="rounded-lg text-xs"
          />
        )}
      </div>
      {(type === "formdata" || type === "urlencoded") && <KeyValueField key={type} name={`body.${type}`} />}
      {type === "raw" && (
        <MonacoField name="body.raw" language={language === "text" ? "plaintext" : language} height="260px" className="rounded-lg" />
      )}
      <div hidden={type !== "binary"}>
        <InputField name="body.binary" type="file" />
      </div>
    </div>
  );
}
