import { KeyValueEditor, type KeyValueEditorProps } from "@/components/key-value-editor";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";

export type KeyValueFieldProps = WithHookFormProps<KeyValueEditorProps>;
export const KeyValueField = withHookForm<KeyValueEditorProps>(KeyValueEditor);

