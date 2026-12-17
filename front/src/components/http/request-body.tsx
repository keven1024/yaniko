import { useFormContext, useWatch } from "react-hook-form";
import { InputField, KeyValueField, MonacoField, SelectField } from "@/components/field";
import type { KeyValueItem } from "@/components/key-value-editor";

const modes = [
  { value: "none", label: "none" },
  { value: "formdata", label: "form-data" },
  { value: "urlencoded", label: "x-www-form-urlencoded" },
  { value: "raw", label: "raw" },
  { value: "binary", label: "binary" },
] as const;

const languages = ["text", "json", "html", "xml", "javascript"] as const;

export type RequestBodyValues = {
  type: (typeof modes)[number]["value"];
  language: (typeof languages)[number];
  formdata?: KeyValueItem[];
  urlencoded?: KeyValueItem[];
  raw?: string;
  binary?: File | null;
};

export default function RequestBody() {
  const { control } = useFormContext<{ body: RequestBodyValues }>();
  const [type, language] = useWatch({
    control,
    name: ["body.type", "body.language"],
  });

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap gap-2">
        <SelectField name="body.type" defaultValue="none" options={[...modes]} className="rounded-lg text-xs">
          {() => modes.find(({ value }) => value === type)?.label}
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
        <InputField name="body.binary" type="file" aria-label="Binary file" />
      </div>
    </div>
  );
}
