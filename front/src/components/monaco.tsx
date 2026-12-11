import Editor, { type EditorProps } from "@monaco-editor/react";

type MonacoProps = Omit<EditorProps, "className" | "defaultValue" | "onChange" | "value"> & {
  value?: string;
  onChange?: (value: string) => void;
  className?: string;
};

export default function Monaco({ value, onChange, language, height = "220px", className, options, ...props }: MonacoProps) {
  return (
    <div className={`overflow-hidden rounded-xl border bg-background ${className ?? ""}`}>
      <Editor
        {...props}
        language={language}
        value={value ?? ""}
        height={height}
        onChange={(nextValue) => onChange?.(nextValue ?? "")}
        options={{
          automaticLayout: true,
          fontSize: 12,
          minimap: { enabled: false },
          padding: { top: 12, bottom: 12 },
          scrollBeyondLastLine: false,
          wordWrap: "on",
          ...options,
        }}
      />
    </div>
  );
}
