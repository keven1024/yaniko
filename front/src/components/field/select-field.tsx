import type { ReactNode, Ref } from "react";
import { cn } from "cn";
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

type SelectControlProps = SelectRenderProps & {
  onChange?: (value: string) => void;
  onBlur?: () => void;
  ref?: Ref<HTMLButtonElement>;
  children?: (props: SelectRenderProps) => ReactNode;
  className?: string;
  disabled?: boolean;
  invalid?: boolean;
};

function defaultRender({ placeholder }: SelectRenderProps) {
  return <SelectValue placeholder={placeholder} />;
}

function SelectControl({
  value,
  onChange,
  onBlur,
  ref,
  children = defaultRender,
  placeholder,
  options,
  className,
  invalid,
  disabled,
}: SelectControlProps) {
  return (
    <Select value={value} onValueChange={(next) => onChange?.(next ?? "")} disabled={disabled}>
      <SelectTrigger
        ref={ref}
        onBlur={onBlur}
        disabled={disabled}
        aria-invalid={invalid || undefined}
        className={cn("h-9! w-full rounded-xl", className)}
      >
        {children({ value, placeholder, options })}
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

export const SelectField = withHookForm(withLabel(SelectControl));
