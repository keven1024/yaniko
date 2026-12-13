import { MultiSelect, type MultiSelectProps } from "@/components/multi-select";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

export type { MultiSelectOption as MultiSelectFieldOption } from "@/components/multi-select";

function MultiSelectControl({ value, ...rest }: MultiSelectProps) {
  return <MultiSelect {...rest} value={value ?? []} />;
}

export type MultiSelectFieldProps = WithHookFormProps<WithLabelProps<MultiSelectProps>>;
export const MultiSelectField = withHookForm<WithLabelProps<MultiSelectProps>>(withLabel(MultiSelectControl));
