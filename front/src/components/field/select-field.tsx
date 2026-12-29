import type { ComponentProps, ComponentType, ReactNode } from "react";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

export type SelectFieldOption<T extends string = string> = {
  label?: ReactNode;
  value: T;
};

type SelectRenderProps = {
  value: string;
  placeholder?: string;
  options: SelectFieldOption[];
};

type SelectControlProps = SelectRenderProps &
  Omit<ComponentProps<typeof SelectTrigger>, "value" | "onChange" | "children"> & {
    component?: ComponentType<ComponentProps<typeof SelectItem>>;
    onChange?: (value: string) => void;
    children?: (props: SelectRenderProps) => ReactNode;
    invalid?: boolean;
  };

function defaultRender({ placeholder }: SelectRenderProps) {
  return <SelectValue placeholder={placeholder} />;
}

export function SelectControl({
  value,
  onChange,
  children = defaultRender,
  placeholder,
  options,
  component: Item = SelectItem,
  invalid,
  ...props
}: SelectControlProps) {
  return (
    <Select value={value} onValueChange={(next) => onChange?.(next ?? "")} disabled={props.disabled}>
      <SelectTrigger {...props} aria-invalid={invalid || undefined}>
        {children({ value, placeholder, options })}
      </SelectTrigger>
      <SelectContent>
        {options?.map(({ label: optionLabel, value: optionValue }) => (
          <Item key={optionValue} value={optionValue}>
            {optionLabel}
          </Item>
        ))}
      </SelectContent>
    </Select>
  );
}

export const SelectField = withHookForm(withLabel(SelectControl));
