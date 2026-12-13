import type { ReactNode, Ref } from "react";
import { MultiSelect, type MultiSelectOption } from "@/components/multi-select";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

export type MultiSelectFieldOption<T extends string = string> = MultiSelectOption<T>;

type MultiSelectControlProps = {
  name?: string;
  value: readonly string[];
  onChange?: (value: string[]) => void;
  onBlur?: () => void;
  ref?: Ref<HTMLDivElement>;
  placeholder?: string;
  emptyMessage?: ReactNode;
  options: MultiSelectFieldOption[];
  className?: string;
  disabled?: boolean;
  required?: boolean;
  invalid?: boolean;
};

function MultiSelectControl({ value, onChange, options, ...rest }: MultiSelectControlProps) {
  return <MultiSelect {...rest} options={options} value={value ?? []} onValueChange={onChange} />;
}

export type MultiSelectFieldProps = WithHookFormProps<WithLabelProps<MultiSelectControlProps>>;
export const MultiSelectField = withHookForm<WithLabelProps<MultiSelectControlProps>>(withLabel(MultiSelectControl));
