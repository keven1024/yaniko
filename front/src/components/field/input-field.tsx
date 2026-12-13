import type { ComponentProps } from "react";
import { Input } from "@/components/ui/input";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

type InputControlProps = ComponentProps<typeof Input> & { invalid?: boolean };

function InputControl({ invalid, ...props }: InputControlProps) {
  return <Input {...props} aria-invalid={invalid || undefined} />;
}

export const InputField = withHookForm(withLabel(InputControl));
