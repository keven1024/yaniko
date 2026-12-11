import { useState } from "react";
import type { EditorProps } from "@monaco-editor/react";
import Monaco from "@/components/monaco";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

type MonacoControlProps = Omit<EditorProps, "className" | "defaultValue" | "onChange" | "value" | "options" | "language" | "defaultLanguage"> & {
  value?: string;
  onChange?: (value: string) => void;
  invalid?: boolean;
  className?: string;
  editorOptions?: EditorProps["options"];
  language?: string;
};

type MonacoWithSelectControlProps = Omit<MonacoControlProps, "language"> & { options?: string[] };

export function MonacoControl({ value, onChange, invalid, className, editorOptions, height = "220px", language, ...props }: MonacoControlProps) {
  return (
    <Monaco
      {...props}
      value={value}
      onChange={onChange}
      language={language}
      height={height}
      className={`${invalid ? "border-destructive" : "border-input"} ${className ?? ""}`}
      options={editorOptions}
    />
  );
}

function MonacoWithSelectControl({ options, ...props }: MonacoWithSelectControlProps) {
  const [language, setLanguage] = useState(options?.[0] ?? "plaintext");

  return (
    <>
      {!!options?.length && (
        <Select value={language} onValueChange={(next) => next && setLanguage(next)}>
          <SelectTrigger size="sm" className="h-7 rounded-md px-2 text-xs">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => <SelectItem key={option} value={option}>{option}</SelectItem>)}
          </SelectContent>
        </Select>
      )}
      <MonacoControl {...props} language={language} />
    </>
  );
}

export type MonacoFieldProps = WithHookFormProps<WithLabelProps<MonacoControlProps>>;
export type MonacoWithSelectFieldProps = WithHookFormProps<WithLabelProps<MonacoWithSelectControlProps>>;
export const MonacoField = withHookForm<WithLabelProps<MonacoControlProps>>(withLabel(MonacoControl));
export const MonacoWithSelectField = withHookForm<WithLabelProps<MonacoWithSelectControlProps>>(withLabel(MonacoWithSelectControl));
