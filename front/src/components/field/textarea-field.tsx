import type { ComponentProps, ReactNode } from "react";
import type { FieldError, RegisterOptions } from "react-hook-form";
import { Textarea } from "@/components/ui/textarea";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { FormLabel } from "./label";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";

type TextareaControlProps = ComponentProps<typeof Textarea> & {
  label?: ReactNode;
  description?: ReactNode;
  error?: FieldError;
  invalid?: boolean;
  rules?: RegisterOptions;
};

function TextareaControl({ label, description, error, invalid, rules, id, ...props }: TextareaControlProps) {
  const textareaId = id ?? props.name;
  return (
    <Field data-invalid={invalid || undefined} className="min-w-0">
      <FormLabel label={label} rules={rules} />
      <Textarea {...props} id={textareaId} aria-invalid={invalid || undefined} />
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldErrorMessage errors={error ? [error] : []} />
    </Field>
  );
}

export type TextareaFieldProps = WithHookFormProps<TextareaControlProps>;
export const TextareaField = withHookForm<TextareaControlProps>(TextareaControl);
