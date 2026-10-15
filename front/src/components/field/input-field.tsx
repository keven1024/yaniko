import type { ComponentProps, ReactNode } from "react";
import { Input } from "@/components/ui/input";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { FormLabel } from "./label";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import type { FieldError, RegisterOptions } from "react-hook-form";

type InputControlProps = ComponentProps<typeof Input> & {
  label?: ReactNode;
  description?: ReactNode;
  error?: FieldError;
  invalid?: boolean;
  rules?: RegisterOptions;
};

function InputControl({ label, description, error, invalid, rules, id, ...props }: InputControlProps) {
  const inputId = id ?? props.name;
  return (
    <Field data-invalid={invalid || undefined} className="min-w-0">
      <FormLabel label={label} rules={rules} />
      <Input {...props} id={inputId} aria-invalid={invalid || undefined} />
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldErrorMessage errors={error ? [error] : []} />
    </Field>
  );
}

export type InputFieldProps = WithHookFormProps<InputControlProps>;
export const InputField = withHookForm<InputControlProps>(InputControl);
