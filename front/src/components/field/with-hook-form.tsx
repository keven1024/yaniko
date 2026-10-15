import type { ComponentType } from "react";
import {
  Controller,
  useFormContext,
  type FieldError,
  type FieldValues,
  type RegisterOptions,
} from "react-hook-form";

export type WithHookFormProps<P> = {
  name: string;
  rules?: RegisterOptions<FieldValues, string>;
  defaultValue?: P extends { value?: infer V } ? V : unknown;
} & Omit<P, "name" | "value" | "onChange" | "onBlur" | "ref" | "error" | "invalid">;

type HookFormStateProps = {
  error?: FieldError;
  invalid?: boolean;
};

function withHookForm<P extends object>(Component: ComponentType<P>) {
  return function HookFormField(props: WithHookFormProps<P>) {
    const { control } = useFormContext();
    const { name, rules, defaultValue, ...componentProps } = props;

    return (
      <Controller
        control={control}
        name={name}
        rules={rules}
        defaultValue={defaultValue as never}
        render={({ field, fieldState }) => (
          <Component
            {...({
              ...componentProps,
              ...field,
              rules,
              error: fieldState.error,
              invalid: fieldState.invalid,
            } as unknown as P & HookFormStateProps)}
          />
        )}
      />
    );
  };
}

export default withHookForm;
