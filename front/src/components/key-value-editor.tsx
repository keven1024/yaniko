import { useState, type ReactNode } from "react";
import { Plus, Trash2 } from "lucide-react";
import { Field, FieldDescription } from "@/components/ui/field";
import { FormLabel } from "@/components/field/label";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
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

export type KeyValueItem = {
  key?: string;
  value?: string;
};

export type KeyValueEditorProps = {
  value: KeyValueItem[];
  onChange: (value: KeyValueItem[]) => void;
  label?: ReactNode;
  description?: ReactNode;
  placeholder?: string;
  className?: string;
};

function parseRows(raw: string): KeyValueItem[] {
  if (!raw) return [];

  return raw.split(/\r?\n/).map((line) => {
    const separatorIndex = line.indexOf(":");
    if (separatorIndex < 0) return { key: line.trim() };

    return {
      key: line.slice(0, separatorIndex).trim(),
      value: line.slice(separatorIndex + 1).trim(),
    };
  });
}

function serializeRows(rows: KeyValueItem[]): string {
  return rows
    ?.map(({ key, value }) => {
      if (key === undefined && value === undefined) return "";
      if (value !== undefined) return `${key ?? ""}:${value}`;
      return key ?? "";
    })
    .join("\n");
}

export function KeyValueEditor({
  value = [],
  onChange,
  label,
  description,
  placeholder,
  className,
}: KeyValueEditorProps) {
  const [mode, setMode] = useState<"form" | "raw">("form");
  const rawValue = serializeRows(value);

  function updateRow(index: number, key: keyof KeyValueItem, nextValue: string) {
    onChange(value.map((row, rowIndex) => (
      rowIndex === index ? { ...row, [key]: nextValue } : row
    )));
  }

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
          {value.length > 0 ? (
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Key</TableHead>
                  <TableHead>Value</TableHead>
                  <TableHead className="w-10 text-right">Action</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {value.map((row, index) => (
                  <TableRow key={index}>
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
          ) : (
            <p className="py-3 text-sm text-muted-foreground">No entries.</p>
          )}
          <Button
            type="button"
            variant="outline"
            size="sm"
            className="mt-3"
            onClick={() => onChange([...value, {}])}
          >
            <Plus />
            Add row
          </Button>
        </TabsContent>

        <TabsContent value="raw" className="pt-2">
          <Textarea
            value={rawValue}
            onChange={(event) => onChange(parseRows(event.target.value))}
            placeholder={placeholder ?? "Key: Value"}
            rows={6}
            className={className ?? "font-mono text-xs"}
          />
        </TabsContent>
      </Tabs>
      {description && <FieldDescription>{description}</FieldDescription>}
    </Field>
  );
}

