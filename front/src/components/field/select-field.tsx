import type { ReactNode, Ref } from "react";
import { cn } from "cn";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

export type SelectFieldOption<T extends string = string> = {
  label?: ReactNode;
  value: T;
};

type SelectRenderProps<T extends string> = {
  value: T;
  placeholder?: string;
  options: SelectFieldOption<T>[];
};

type SelectControlProps<T extends string = string> = {
  name?: string;
  value: T;
  onChange?: (value: T) => void;
  onBlur?: () => void;
  ref?: Ref<HTMLButtonElement>;
  placeholder?: string;
  options: SelectFieldOption<T>[];
  children?: (props: SelectRenderProps<T>) => ReactNode;
  className?: string;
  triggerClassName?: string;
  disabled?: boolean;
  required?: boolean;
  invalid?: boolean;
};

function defaultRender<T extends string>({ placeholder }: SelectRenderProps<T>) {
  return <SelectValue placeholder={placeholder} />;
}

function SelectControl(props: SelectControlProps) {
  const {
    value,
    onChange,
    children = defaultRender,
    placeholder,
    options,
    className,
    triggerClassName,
    invalid,
    disabled,
    required,
    ...rest
  } = props || {};
  const renderValue = children as (props: SelectRenderProps<string>) => ReactNode;

  return (
      <Select
        name={rest.name}
        value={value}
        onValueChange={(nextValue) => onChange?.(String(nextValue ?? "") as typeof value)}
        disabled={disabled}
        required={required}
      >
        <SelectTrigger
          id={rest.name}
          {...rest}
          disabled={disabled}
          aria-invalid={invalid || undefined}
          className={cn("h-9 w-full rounded-xl", triggerClassName)}
        >
          {renderValue({ value, placeholder, options })}
        </SelectTrigger>
        <SelectContent>
          {options?.map(({ label: optionLabel, value: optionValue }) => (
            <SelectItem key={optionValue} value={optionValue}>
              {optionLabel}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
  );
}

export type SelectFieldProps = WithHookFormProps<WithLabelProps<SelectControlProps>>;
export const SelectField = withHookForm<WithLabelProps<SelectControlProps>>(withLabel(SelectControl));
