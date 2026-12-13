"use client";

import type { ReactNode } from "react";
import { cn } from "cn";

import {
  Combobox,
  ComboboxChip,
  ComboboxChips,
  ComboboxChipsInput,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxItem,
  ComboboxList,
  ComboboxValue,
  useComboboxAnchor,
} from "@/components/ui/combobox";
import { Item, ItemContent, ItemDescription, ItemTitle } from "@/components/ui/item";

export type MultiSelectOption<T extends string = string> = {
  label?: ReactNode;
  desc?: ReactNode;
  value: T;
};

export type MultiSelectProps<T extends string = string> = {
  options: readonly (MultiSelectOption<T> | T)[];
  value?: readonly T[];
  onChange?: (value: T[]) => void;
  placeholder?: string;
  emptyMessage?: ReactNode;
  className?: string;
  disabled?: boolean;
  invalid?: boolean;
  onBlur?: () => void;
};

export function MultiSelect<T extends string = string>({
  options,
  value,
  onChange,
  placeholder = "Select items…",
  emptyMessage = "No items found.",
  className,
  disabled,
  invalid,
  onBlur,
}: MultiSelectProps<T>) {
  const anchorRef = useComboboxAnchor();

  const optionsByValue = new Map<T, MultiSelectOption<T>>(
    options.map((option) => (typeof option === "string" ? [option, { value: option }] : [option.value, option])),
  );

  return (
    <Combobox
      multiple
      autoHighlight
      items={[...optionsByValue.keys()]}
      value={value}
      itemToStringLabel={(item) => {
        const label = optionsByValue.get(item)?.label;
        return typeof label === "string" || typeof label === "number" ? String(label) : item;
      }}
      onValueChange={onChange}
      disabled={disabled}
    >
      <ComboboxChips ref={anchorRef} className={cn("w-full", className)}>
        <ComboboxValue>
          {(values: readonly T[]) => (
            <>
              {values.map((item) => (
                <ComboboxChip key={item}>{optionsByValue.get(item)?.label ?? item}</ComboboxChip>
              ))}
              <ComboboxChipsInput
                disabled={disabled}
                aria-invalid={invalid || undefined}
                placeholder={values.length ? undefined : placeholder}
                onBlur={onBlur}
              />
            </>
          )}
        </ComboboxValue>
      </ComboboxChips>
      <ComboboxContent anchor={anchorRef}>
        <ComboboxEmpty>{emptyMessage}</ComboboxEmpty>
        <ComboboxList>
          {(item: T) => {
            const { label, desc } = optionsByValue.get(item) ?? {};
            return (
              <ComboboxItem key={item} value={item}>
                {desc == null ? (
                  (label ?? item)
                ) : (
                  <Item size="xs" className="p-0">
                    <ItemContent>
                      <ItemTitle className="whitespace-nowrap">{label ?? item}</ItemTitle>
                      <ItemDescription className="text-xs">{desc}</ItemDescription>
                    </ItemContent>
                  </Item>
                )}
              </ComboboxItem>
            );
          }}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  );
}
