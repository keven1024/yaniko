import type { ComponentType, ReactNode } from "react";
import type { FieldError, RegisterOptions } from "react-hook-form";
import { cn } from "cn";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { FormLabel } from "./label";

type LabelProps = {
  label?: ReactNode;
  description?: ReactNode;
  rules?: RegisterOptions;
  error?: FieldError;
  invalid?: boolean;
  fieldClassName?: string;
};

export type WithLabelProps<P> = P & LabelProps;

function withLabel<P extends object>(Component: ComponentType<P>) {
  return function LabeledComponent({ label, rules, description, error, invalid, fieldClassName, ...props }: WithLabelProps<P>) {
    return (
      <Field data-invalid={invalid || undefined} className={cn("min-w-0", fieldClassName)}>
        <FormLabel label={label} rules={rules} />
        <Component {...({ ...props, invalid } as P)} />
        {description && <FieldDescription>{description}</FieldDescription>}
        <FieldErrorMessage errors={error ? [error] : []} />
      </Field>
    );
  };
}

export default withLabel;
