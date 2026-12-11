import type { ComponentProps } from "react";
import { Input } from "@/components/ui/input";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

type InputControlProps = ComponentProps<typeof Input> & { invalid?: boolean };

function InputControl({ invalid, ...props }: InputControlProps) {
  return <Input {...props} aria-invalid={invalid || undefined} />;
}

export type InputFieldProps = WithHookFormProps<WithLabelProps<InputControlProps>>;
export const InputField = withHookForm<WithLabelProps<InputControlProps>>(withLabel(InputControl));
