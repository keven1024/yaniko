import type { ComponentProps } from "react";
import { Textarea } from "@/components/ui/textarea";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

type TextareaControlProps = ComponentProps<typeof Textarea> & { invalid?: boolean };

function TextareaControl({ invalid, ...props }: TextareaControlProps) {
  return <Textarea {...props} aria-invalid={invalid || undefined} />;
}

const LabeledTextarea = withLabel(TextareaControl);
export type TextareaFieldProps = WithHookFormProps<WithLabelProps<TextareaControlProps>>;
export const TextareaField = withHookForm<WithLabelProps<TextareaControlProps>>(LabeledTextarea);
