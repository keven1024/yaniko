import { useState } from "react";
import Monaco, { type MonacoProps } from "@/components/monaco";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import withHookForm from "./with-hook-form";
import withLabel from "./with-label";

type MonacoControlProps = Omit<MonacoProps, "options" | "defaultLanguage"> & {
  invalid?: boolean;
  editorOptions?: MonacoProps["options"];
};

type MonacoWithSelectControlProps = Omit<MonacoControlProps, "language"> & { options?: string[] };

export function MonacoControl({ invalid, className, editorOptions, ...props }: MonacoControlProps) {
  return <Monaco {...props} className={`${invalid ? "border-destructive" : "border-input"} ${className ?? ""}`} options={editorOptions} />;
}

function MonacoWithSelectControl({ options, ...props }: MonacoWithSelectControlProps) {
  const [language, setLanguage] = useState(options?.[0] ?? "plaintext");

  return (
    <>
      {!!options?.length && (
        <Select value={language} onValueChange={(next) => next && setLanguage(next)}>
          <SelectTrigger size="sm" className="h-7 rounded-md px-2 text-xs">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => (
              <SelectItem key={option} value={option}>
                {option}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
      <MonacoControl {...props} language={language} />
    </>
  );
}

export const MonacoField = withHookForm(withLabel(MonacoControl));
export const MonacoWithSelectField = withHookForm(withLabel(MonacoWithSelectControl));
