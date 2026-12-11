import { useState, type ReactNode } from "react";
import Editor, { type EditorProps } from "@monaco-editor/react";
import type { FieldError, RegisterOptions } from "react-hook-form";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { FormLabel } from "./label";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";

type MonacoControlProps = Omit<EditorProps, "className" | "defaultValue" | "onChange" | "value" | "options" | "language" | "defaultLanguage"> & {
  value?: string;
  onChange?: (value: string) => void;
  label?: ReactNode;
  description?: ReactNode;
  error?: FieldError;
  invalid?: boolean;
  rules?: RegisterOptions;
  className?: string;
  options?: string[];
  editorOptions?: EditorProps["options"];
};

export function MonacoControl({
  label,
  description,
  error,
  invalid,
  rules,
  value,
  onChange,
  className,
  options,
  editorOptions,
  height = "220px",
  ...props
}: MonacoControlProps) {
  const [language, setLanguage] = useState(options?.[0] ?? "plaintext");

  return (
    <Field data-invalid={invalid || undefined} className="min-w-0">
      <div className="flex items-center justify-between gap-3">
        <FormLabel label={label} rules={rules} />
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
      </div>
      <div
        data-invalid={invalid || undefined}
        className={`overflow-hidden rounded-xl border bg-background ${invalid ? "border-destructive" : "border-input"} ${className ?? ""}`}
      >
        <Editor
          {...props}
          language={language}
          value={value ?? ""}
          height={height}
          onChange={(nextValue) => onChange?.(nextValue ?? "")}
          options={{
            automaticLayout: true,
            fontSize: 12,
            minimap: { enabled: false },
            padding: { top: 12, bottom: 12 },
            scrollBeyondLastLine: false,
            wordWrap: "on",
            ...editorOptions,
          }}
        />
      </div>
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldErrorMessage errors={error ? [error] : []} />
    </Field>
  );
}

export type MonacoFieldProps = WithHookFormProps<Omit<MonacoControlProps, "language" | "defaultLanguage">>;
export const MonacoField = withHookForm<MonacoControlProps>(MonacoControl);
