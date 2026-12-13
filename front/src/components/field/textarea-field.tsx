import type { ComponentProps } from "react";
import { Textarea } from "@/components/ui/textarea";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

type TextareaControlProps = ComponentProps<typeof Textarea> & { invalid?: boolean };

function TextareaControl({ invalid, ...props }: TextareaControlProps) {
  return <Textarea {...props} aria-invalid={invalid || undefined} />;
}

export const TextareaField = withHookForm(withLabel(TextareaControl));
