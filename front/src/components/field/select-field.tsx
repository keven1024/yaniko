import type { ReactNode, Ref } from "react";
import { cn } from "cn";
import type { FieldError, RegisterOptions } from "react-hook-form";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Field, FieldDescription, FieldError as FieldErrorMessage } from "@/components/ui/field";
import { FormLabel } from "./label";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";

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
  label?: ReactNode;
  description?: ReactNode;
  placeholder?: string;
  options: SelectFieldOption<T>[];
  children?: (props: SelectRenderProps<T>) => ReactNode;
  className?: string;
  triggerClassName?: string;
  disabled?: boolean;
  required?: boolean;
  rules?: RegisterOptions;
  error?: FieldError;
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
    label,
    rules,
    className,
    triggerClassName,
    description,
    error,
    invalid,
    disabled,
    required,
    ...rest
  } = props || {};
  const renderValue = children as (props: SelectRenderProps<string>) => ReactNode;

  return (
    <Field data-invalid={invalid || undefined} className={className}>
      <FormLabel label={label} rules={rules} />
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
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldErrorMessage errors={error ? [error] : []} />
    </Field>
  );
}

export type SelectFieldProps = WithHookFormProps<SelectControlProps>;
export const SelectField = withHookForm<SelectControlProps>(SelectControl);
