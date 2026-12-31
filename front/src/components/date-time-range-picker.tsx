import { useState } from "react";
import dayjs from "dayjs";
import { CalendarIcon } from "lucide-react";
import type { DateRange } from "react-day-picker";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { Calendar } from "@/components/ui/calendar";
import { Input } from "@/components/ui/input";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { cn } from "@/lib/utils";

export type DateTimeRange = {
  from?: Date;
  to?: Date;
};

type DateTimeRangeProps = {
  value?: DateTimeRange;
  onChange?: (value: DateTimeRange | undefined) => void;
  /** Each shortcut value is a duration in minutes. */
  options?: readonly { label?: string; value: number }[];
};

export type DateTimeRangePickerProps = DateTimeRangeProps & {
  onBlur?: () => void;
  id?: string;
  placeholder?: string;
  className?: string;
  disabled?: boolean;
  invalid?: boolean;
  align?: "start" | "center" | "end";
};

function useDefaultOptions() {
  const { t } = useTranslation();
  return [
    { label: t("common.dateRange.options.m30"), value: 30 },
    { label: t("common.dateRange.options.h1"), value: 60 },
    { label: t("common.dateRange.options.h6"), value: 6 * 60 },
    { label: t("common.dateRange.options.h12"), value: 12 * 60 },
    { label: t("common.dateRange.options.h24"), value: 24 * 60 },
    { label: t("common.dateRange.options.d7"), value: 7 * 24 * 60 },
    { label: t("common.dateRange.options.d30"), value: 30 * 24 * 60 },
  ];
}

const DATE_FORMAT = "YYYY-MM-DD HH:mm";

function applyTime(day: Date | undefined, time: Date | undefined, fallback: [number, number]) {
  if (!day) return undefined;
  const next = new Date(day);
  next.setHours(time?.getHours() ?? fallback[0], time?.getMinutes() ?? fallback[1], 0, 0);
  return next;
}

function DateTimeRange({ value, onChange, options }: DateTimeRangeProps) {
  const { t } = useTranslation();
  const defaultOptions = useDefaultOptions();
  const items = options ?? defaultOptions;
  const [month, setMonth] = useState(() => value?.from ?? value?.to ?? new Date());

  const selectOption = (minutes: number) => {
    const to = dayjs().startOf("minute").toDate();
    setMonth(to);
    onChange?.({ from: dayjs(to).subtract(minutes, "minute").toDate(), to });
  };

  const handleSelect = (range: DateRange | undefined) => {
    if (!range?.from) {
      onChange?.({});
      return;
    }
    onChange?.({
      from: applyTime(range.from, value?.from, [0, 0]),
      to: applyTime(range.to, value?.to, [23, 59]),
    });
  };

  const setDateTime = (part: "from" | "to", input: string) => {
    const date = input ? dayjs(input).toDate() : undefined;
    if (date) setMonth(date);
    onChange?.({ ...value, [part]: date });
  };

  return (
    <>
      <div className="flex flex-wrap justify-center">
        <Calendar
          mode="range"
          month={month}
          onMonthChange={setMonth}
          selected={value?.from ? { from: value.from, to: value.to } : undefined}
          onSelect={handleSelect}
          numberOfMonths={1}
        />
        {items.length > 0 && (
          <div className="flex min-w-28 flex-1 flex-col gap-1 border-l p-3">
            {items.map(({ label, value: minutes }) => (
              <Button key={minutes} type="button" variant="ghost" className="justify-start" onClick={() => selectOption(minutes)}>
                {label ?? t("common.dateRange.options.fallback", { minutes })}
              </Button>
            ))}
          </div>
        )}
      </div>
      <div className="grid gap-3 border-t p-3 sm:grid-cols-2">
        {(
          [
            ["from", t("common.dateRange.startTime")],
            ["to", t("common.dateRange.endTime")],
          ] as const
        ).map(([part, label]) => (
          <div key={part} className="flex flex-col gap-1.5">
            <span className="text-xs font-normal text-muted-foreground">{label}</span>
            <Input
              type="datetime-local"
              value={value?.[part] ? dayjs(value[part]).format("YYYY-MM-DD[T]HH:mm") : ""}
              onChange={({ target }) => setDateTime(part, target.value)}
              className="h-8 rounded-lg text-xs"
            />
          </div>
        ))}
      </div>
    </>
  );
}

export function DateTimeRangePicker({
  value,
  onChange,
  placeholder,
  className,
  invalid,
  align = "start",
  options,
  ...buttonProps
}: DateTimeRangePickerProps) {
  const { t } = useTranslation();
  const label = value?.from
    ? value.to
      ? `${dayjs(value.from).format(DATE_FORMAT)} – ${dayjs(value.to).format(DATE_FORMAT)}`
      : `${dayjs(value.from).format(DATE_FORMAT)} – …`
    : (placeholder ?? t("common.dateRange.placeholder"));

  return (
    <Popover>
      <PopoverTrigger
        render={
          <Button
            {...buttonProps}
            type="button"
            variant="outline"
            aria-invalid={invalid || undefined}
            className={cn("w-full justify-start px-2.5 font-normal", !value?.from && "text-muted-foreground", className)}
          >
            <CalendarIcon data-icon="inline-start" />
            <span className="truncate">{label}</span>
          </Button>
        }
      />
      <PopoverContent align={align} className="w-auto max-w-[calc(100vw-1rem)] gap-0 p-0">
        <DateTimeRange value={value} onChange={onChange} options={options} />
      </PopoverContent>
    </Popover>
  );
}
