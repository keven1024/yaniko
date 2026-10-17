import { useFormContext, useFormState } from "react-hook-form";
import AsyncButton from "../../components/async-button";

type onClickProps = {
    form: ReturnType<typeof useFormContext>,
    event: React.MouseEvent<HTMLButtonElement>,
    formState: ReturnType<typeof useFormState>,
}
export interface FormButtonProps extends Omit<React.ComponentProps<typeof AsyncButton>, "onClick"> {
    onClick: (props: onClickProps) => Promise<void>
}

const FormButton = (props: FormButtonProps) => {
    const { onClick, disabled, ...rest } = props || {};
    const form = useFormContext();
    const formState = useFormState({ control: form.control });
    return (
        <AsyncButton {...{
            disabled: disabled ?? !formState.isDirty,
            ...rest,
            onClick: async (event) => await onClick({ form, formState, event })
        }} />
    );
};

export default FormButton;
