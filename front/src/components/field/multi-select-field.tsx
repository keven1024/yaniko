import { MultiSelect, type MultiSelectProps } from "@/components/multi-select";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

export type { MultiSelectOption as MultiSelectFieldOption } from "@/components/multi-select";

function MultiSelectControl({ value, ...rest }: MultiSelectProps) {
  return <MultiSelect {...rest} value={value ?? []} />;
}

export const MultiSelectField = withHookForm(withLabel(MultiSelectControl));
