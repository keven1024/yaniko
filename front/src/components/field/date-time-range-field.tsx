import { DateTimeRangePicker } from "@/components/date-time-range-picker";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

export const DateTimeRangeField = withHookForm(withLabel(DateTimeRangePicker));
