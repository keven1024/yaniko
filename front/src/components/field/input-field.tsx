import type { ChangeEvent, ComponentProps } from "react";
import { Input } from "@/components/ui/input";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

type InputControlProps = Omit<ComponentProps<typeof Input>, "onChange"> & {
  invalid?: boolean;
  onChange?: (value: ChangeEvent<HTMLInputElement> | File | null) => void;
};

function InputControl({ invalid, value, onChange, ...props }: InputControlProps) {
  const inputProps =
    props.type === "file"
      ? {
          value: undefined,
          onChange: ({ currentTarget }: ChangeEvent<HTMLInputElement>) => onChange?.(currentTarget.files?.[0] ?? null),
        }
      : { value, onChange };

  return <Input {...props} {...inputProps} aria-invalid={invalid || undefined} />;
}

export const InputField = withHookForm(withLabel(InputControl));
