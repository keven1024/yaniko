import { useMemo, useState, type ReactNode } from "react";
import { X } from "lucide-react";
import { Button } from "@/components/ui/button";
import HookForm from "@/components/field/hook-form";
import FormButton from "@/components/field/form-button";
import { InputField, type InputFieldProps } from "@/components/field/input-field";
import { SelectField, type SelectFieldOption } from "@/components/field/select-field";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { parseCommand, splitUnescaped } from "@/utils/command";
import showDialog from "@/utils/show-dialog";

type CommandFormField = {
  com: typeof InputField | typeof SelectField;
  key: string;
  label?: ReactNode;
  placeholder?: string;
  description?: ReactNode;
  rules?: InputFieldProps["rules"];
  className?: string;
  options?: SelectFieldOption[];
};

type CommandFormValues = Record<string, any>;

export type CommandOptions = {
  label: string;
  prefix: string[];
  desc: string;
  Fields?: CommandFormField[];
  cmdToForm?: (cmd: string) => CommandFormValues;
  formToCmd?: (values: CommandFormValues, cmd: string) => string;
};

type ParsedCommand = {
  command: string;
  args: string[];
  index: number | null;
} & CommandOptions;

type HideDialog = (value?: unknown, closeType?: "resolve" | "reject") => void;

function CommandDialogForm({
  defaultValues,
  definition,
  onSubmit,
  hide,
}: {
  defaultValues: string;
  definition: ParsedCommand;
  onSubmit: (value: string) => void;
  hide: HideDialog;
}) {
  const { command, Fields, cmdToForm, formToCmd } = definition || {};
  const hasFields = (Fields?.length ?? 0) > 0;
  const [mode, setMode] = useState<"form" | "raw">(hasFields ? "form" : "raw");
  const formDefaultValues = {
    ...(cmdToForm?.(defaultValues) ?? {}),
    raw: defaultValues,
  };

  return (
    <HookForm<CommandFormValues> defaultValues={formDefaultValues}>
      <div className="space-y-4">
        {hasFields ? (
          <Tabs value={mode} onValueChange={(value) => setMode(value as "form" | "raw")}>
            <TabsList className="w-full">
              <TabsTrigger value="form">Form</TabsTrigger>
              <TabsTrigger value="raw">Raw</TabsTrigger>
            </TabsList>
            <TabsContent value="form" className="space-y-4 pt-2">
              {(Fields ?? []).map(({ com: Component, key, options, ...rest }) => (
                Component === SelectField ? (
                  <SelectField key={key} name={key} options={options ?? []} {...rest} />
                ) : (
                  <InputField key={key} name={key} {...rest} />
                )
              ))}
            </TabsContent>
            <TabsContent value="raw" className="pt-2">
              <InputField name="raw" autoFocus className="font-mono text-xs" />
            </TabsContent>
          </Tabs>
        ) : (
          <InputField name="raw" label="Raw command" autoFocus className="font-mono text-xs" />
        )}
        <div className="flex justify-end gap-2">
          <Button type="button" variant="outline" onClick={() => hide()}>Cancel</Button>
          <FormButton
            type="button"
            disabled={false}
            onClick={async ({ form }) => {
              await form.handleSubmit((data) => {
                const formValues = data as CommandFormValues;
                const value = mode === "raw"
                  ? formValues.raw?.trim() ?? ""
                  : (formToCmd?.(formValues, command) ?? "").trim();
                if (!value) return;
                onSubmit(value);
                hide(value);
              })();
            }}
          >
            Save
          </FormButton>
        </div>
      </div>
    </HookForm>
  );
}

export function CommandView({ value, onChange, options = [] }: { value: string; onChange: (value: string) => void, options?: CommandOptions[] }) {
  const parsedCommands = useMemo(() => parseCommand<ParsedCommand>(value, (result, command, args, index) => {
    const option = options.find((r) => r?.prefix?.includes(command))
    if (option) return [...result, { ...option, command, args, index }];
    return result;
  }), [options, value]);

  function showCommandEditor(command: ParsedCommand) {
    const commandValue = [command.command, ...command.args].join(":");
    void showDialog({
      title: command.index === null ? "Insert command" : "Edit command",
      description: command.desc,
      render: ({ hide }) => (
        <CommandDialogForm
          defaultValues={commandValue}
          definition={command}
          hide={hide}
          onSubmit={(nextCommand) => {
            const pathSegments = splitUnescaped(value, "/");
            if (command.index === null) pathSegments.push(nextCommand);
            else pathSegments[command.index] = nextCommand;
            onChange(pathSegments.join("/"));
          }}
        />
      ),
    });
  }

  function deleteCommand(index: number | null) {
    if (index === null) return;
    const pathSegments = splitUnescaped(value, "/");
    pathSegments.splice(index, 1);
    onChange(pathSegments.join("/"));
  }

  return (
    <>
      <div className="flex min-h-12 flex-wrap items-center gap-2 rounded-xl border border-dashed p-3">
        {parsedCommands.length > 0 ? parsedCommands.map((command) => {
          const commandValue = [command.command, ...command.args].join(":");
          return (
            <span key={`${commandValue}-${command.index}`} className="inline-flex max-w-full items-center rounded-full border border-border bg-muted font-mono text-xs text-foreground">
              <button
                type="button"
                onClick={() => showCommandEditor(command)}
                className="max-w-[28rem] truncate rounded-l-full py-1 pl-2.5 pr-1.5 transition-colors hover:bg-primary/10"
                title="Edit command"
              >
                <span className="truncate">{commandValue}</span>
              </button>
              <button
                type="button"
                onClick={() => deleteCommand(command.index)}
                className="rounded-r-full p-1.5 text-muted-foreground transition-colors hover:bg-destructive/10 hover:text-destructive"
                aria-label={`Delete command ${commandValue}`}
                title="Delete command"
              >
                <X className="size-3" />
              </button>
            </span>
          );
        }) : (
          <span className="text-xs text-muted-foreground">No commands in the URL.</span>
        )}
      </div>
      <div className="mt-4 space-y-2">
        <p className="text-xs font-medium text-muted-foreground">Insert command</p>
        <div className="flex flex-wrap gap-2">
          {options.map((option) => (
            <button
              key={option.label}
              type="button"
              onClick={() => showCommandEditor({
                ...option,
                command: option?.prefix?.[0] ?? "",
                args: [],
                index: null,
              })}
              className="inline-flex items-center rounded-full border border-dashed border-border px-2.5 py-1 font-mono text-xs text-muted-foreground transition-colors hover:border-primary hover:bg-primary/10 hover:text-foreground"
            >
              + {option.label}
            </button>
          ))}
        </div>
      </div>
    </>
  );
}
