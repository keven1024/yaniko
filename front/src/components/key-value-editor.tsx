import { useEffect, useState, type ReactNode } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Field, FieldDescription } from "@/components/ui/field";
import { FormLabel } from "@/components/field/label";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { MonacoControl } from "./field/monaco-field";

export type KeyValueItem = {
  active?: boolean
  key?: string;
  value?: string;
};

export type KeyValueEditorProps = {
  value: KeyValueItem[];
  onChange: (value: KeyValueItem[]) => void;
  onDiff?: (value: KeyValueItem[], oldValue: KeyValueItem[]) => boolean;
  label?: ReactNode;
  description?: ReactNode;
  placeholder?: string;
  className?: string;
};

export function defaultOnDiff(left: KeyValueItem[], right: KeyValueItem[]) {
  if (left.length !== right.length) return true;

  return left.some((item, index) => {
    const other = right[index];
    return (item.key ?? "") !== (other?.key ?? "")
      || (item.value ?? "") !== (other?.value ?? "");
  });
}

function parseRows(raw: string): KeyValueItem[] {
  if (!raw) return [];

  return raw.split(/\r?\n/).map((line) => {
    const [,activeVal,contentVal] = line.match(/^(\s*\/\/)?(.*)$/) || [];
    const active = !activeVal
    const content = active ? line : contentVal;
    const separatorIndex = content.indexOf(":");
    if (separatorIndex < 0) return { active, key: content.trim() };

    return {
      active,
      key: content.slice(0, separatorIndex).trim(),
      value: content.slice(separatorIndex + 1).trim(),
    };
  });
}

function serializeRows(rows: KeyValueItem[]): string {
  return rows
    ?.map(({ active = true, key, value }) => {
      const prefix = active ? "" : "// ";
      if (key === undefined && value === undefined) return prefix;
      if (value !== undefined) return `${prefix}${key ?? ""}:${value}`;
      return `${prefix}${key ?? ""}`;
    })
    .join("\n");
}

export function KeyValueEditor({
  value,
  onChange,
  label,
  description,
  placeholder,
  className,
  onDiff = defaultOnDiff,
}: KeyValueEditorProps) {
  const [mode, setMode] = useState<"form" | "raw">("form");
  const [state, setState] = useState<KeyValueItem[]>(() => value ?? []);

  function handleChange(nextValue: KeyValueItem[]) {
    setState(nextValue);
    onChange(nextValue);
  }

  useEffect(() => {
    const nextValue = value ?? [];
    if (onDiff?.(value ?? [], state)) {
      setState(nextValue);
    }
  }, [value]);

  return (
    <Field className="min-w-0">
      <Tabs value={mode} onValueChange={(value) => setMode(value as "form" | "raw")}>
        <div className="flex justify-between items-center">
          <FormLabel label={label} />
          <TabsList className="flex self-end">
            <TabsTrigger value="form">Form</TabsTrigger>
            <TabsTrigger value="raw">Raw</TabsTrigger>
          </TabsList>
        </div>

        <TabsContent value="form" className="pt-2">
          <KeyValueEditorForm value={state} onChange={handleChange} />
          <Button
            type="button"
            variant="outline"
            size="sm"
            className="mt-3"
            onClick={() => handleChange([...state, {}])}
          >
            <Plus />
            Add row
          </Button>
        </TabsContent>

        <TabsContent value="raw" className="pt-2">
          <MonacoControl
          language="javascript"
            value={serializeRows(state)}
            onChange={(value) => handleChange(parseRows(value))}
          />
        </TabsContent>
      </Tabs>
      {description && <FieldDescription>{description}</FieldDescription>}
    </Field>
  );
}

type KeyValueEditorFormProps = Pick<KeyValueEditorProps, "value" | "onChange">;

const KeyValueEditorForm = ({ value, onChange }: KeyValueEditorFormProps) => {
  function updateRow<TKey extends keyof KeyValueItem>(
    index: number,
    key: TKey,
    nextValue: KeyValueItem[TKey],
  ) {
    onChange(value.map((row, rowIndex) => (
      rowIndex === index ? { ...row, [key]: nextValue } : row
    )));
  }
  if (value?.length === 0) {
    return <p className="py-3 text-sm text-muted-foreground">No entries.</p>
  }
  return <Table>
    <TableHeader>
      <TableRow>
        <TableHead className="w-7" />
        <TableHead>Key</TableHead>
        <TableHead>Value</TableHead>
        <TableHead className="w-10 text-right">Action</TableHead>
      </TableRow>
    </TableHeader>
    <TableBody>
      {value.map((row, index) => (
        <TableRow key={index}>
          <TableCell>
            <Checkbox
              checked={row.active !== false}
              onCheckedChange={(checked) => updateRow(index, "active", checked === true)}
              aria-label={`Select row ${index + 1}`}
            />
          </TableCell>
          <TableCell>
            <Input
              value={row.key ?? ""}
              onChange={(event) => updateRow(index, "key", event.target.value)}
              placeholder="Key"
              aria-label={`Key ${index + 1}`}
            />
          </TableCell>
          <TableCell>
            <Input
              value={row.value ?? ""}
              onChange={(event) => updateRow(index, "value", event.target.value)}
              placeholder="Value"
              aria-label={`Value ${index + 1}`}
            />
          </TableCell>
          <TableCell className="text-right">
            <Button
              type="button"
              variant="destructive"
              size="icon-sm"
              onClick={() => onChange(value.filter((_, rowIndex) => rowIndex !== index))}
              aria-label={`Delete row ${index + 1}`}
              title="Delete"
            >
              <Trash2 />
            </Button>
          </TableCell>
        </TableRow>
      ))}
    </TableBody>
  </Table>


}
