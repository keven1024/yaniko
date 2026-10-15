import type { ReactNode } from "react";
import type { RegisterOptions } from "react-hook-form";
import { FieldLabel } from "@/components/ui/field";

type FormLabelProps = {
  label?: ReactNode;
  rules?: RegisterOptions;
};

function isRequired(rules?: RegisterOptions) {
  const required = rules?.required;
  return typeof required === "object" ? required.value : Boolean(required);
}

export function FormLabel({ label, rules }: FormLabelProps) {
  if (!label) return null;

  return (
    <FieldLabel>
      {label}
      {isRequired(rules) && <span className="text-destructive" aria-hidden="true">*</span>}
    </FieldLabel>
  );
}
