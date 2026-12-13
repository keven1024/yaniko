import { DateTimeRangePicker, type DateTimeRangePickerProps } from "@/components/date-time-range-picker";
import withHookForm, { type WithHookFormProps } from "./with-hook-form";
import withLabel, { type WithLabelProps } from "./with-label";

export type DateTimeRangeFieldProps = WithHookFormProps<WithLabelProps<DateTimeRangePickerProps>>;

export const DateTimeRangeField = withHookForm<WithLabelProps<DateTimeRangePickerProps>>(withLabel(DateTimeRangePicker));
