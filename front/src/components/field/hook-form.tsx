import { FormProvider, useForm } from "react-hook-form";
import type { UseFormProps, UseFormReturn } from "react-hook-form";

interface HookFormProps<T extends Record<string, any>> extends UseFormProps<T> {
    children: React.ReactNode;
    form?: UseFormReturn<T>;
}

const HookForm = <T extends Record<string, any>>(props: HookFormProps<T>) => {
    const { children, form: _form, ...rest } = props || {};
    const form = useForm<T>(rest);
    return (<FormProvider {...{ ...(_form ?? form) }}>
        {children}
    </FormProvider>
    )
}

export default HookForm;
