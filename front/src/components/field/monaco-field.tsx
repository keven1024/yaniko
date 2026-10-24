import type { ReactNode } from "react";
import Editor, { type EditorProps } from "@monaco-editor/react";
import type { FieldError, RegisterOptions } from "react-hook-form";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { FormLabel } from "./label";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";

type MonacoControlProps = Omit<EditorProps, "className" | "defaultValue" | "onChange" | "value"> & {
  value?: string;
  onChange?: (value: string) => void;
  label?: ReactNode;
  description?: ReactNode;
  error?: FieldError;
  invalid?: boolean;
  rules?: RegisterOptions;
  className?: string;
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
  height = "220px",
  ...props
}: MonacoControlProps) {
  return (
    <Field data-invalid={invalid || undefined} className="min-w-0">
      <FormLabel label={label} rules={rules} />
      <div
        data-invalid={invalid || undefined}
        className={`overflow-hidden rounded-xl border bg-background ${invalid ? "border-destructive" : "border-input"} ${className ?? ""}`}
      >
        <Editor
          {...props}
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
            ...options,
          }}
        />
      </div>
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldErrorMessage errors={error ? [error] : []} />
    </Field>
  );
}

export type MonacoFieldProps = WithHookFormProps<MonacoControlProps>;
export const MonacoField = withHookForm<MonacoControlProps>(MonacoControl);
