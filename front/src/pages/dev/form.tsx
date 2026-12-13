import showDialog from "@/utils/show-dialog";
import { formatJson } from "@/utils/format";
import {
  DateTimeRangeField,
  InputField,
  KeyValueField,
  MonacoField,
  MonacoWithSelectField,
  MultiSelectField,
  SelectField,
  TextareaField,
} from "@/components/field";
import FormButton from "@/components/field/form-button";
import HookForm from "@/components/field/hook-form";
import type { DateTimeRange } from "@/components/date-time-range-picker";
import type { KeyValueItem } from "@/components/key-value-editor";
import Code from "@/components/code";

type DevFormValues = {
  name: string;
  method: string;
  tags: string[];
  description: string;
  payload: string;
  snippet: string;
  headers: KeyValueItem[];
  window: DateTimeRange | undefined;
};

const methodOptions = ["GET", "POST", "PUT", "PATCH", "DELETE"].map((value) => ({ value, label: value }));

const tagOptions = [
  { value: "react", label: "React", desc: "Build interfaces with reusable components." },
  { value: "typescript", label: "TypeScript", desc: "Add static types to JavaScript." },
  { value: "tailwind", label: "Tailwind CSS", desc: "Style elements with utility classes." },
  { value: "base-ui", label: "Base UI", desc: "Accessible React components without preset styles." },
  { value: "vite", label: "Vite" },
];

const initialRange: DateTimeRange = (() => {
  const from = new Date();
  from.setHours(9, 0, 0, 0);
  const to = new Date(from);
  to.setDate(to.getDate() + 2);
  to.setHours(18, 0, 0, 0);
  return { from, to };
})();

export default function DevForm() {
  return (
    <HookForm<DevFormValues>
      defaultValues={{
        name: "",
        method: "GET",
        tags: [],
        description: "",
        payload: `{\n  "ok": true\n}`,
        snippet: `console.log("hello");`,
        headers: [{ key: "Content-Type", value: "application/json", active: true }],
        window: initialRange,
      }}
    >
      <header className="space-y-1">
        <h1 className="text-lg font-semibold tracking-tight">Field components</h1>
        <p className="text-sm text-muted-foreground">Every field in the kit, rendered through react-hook-form.</p>
      </header>

      <div className="flex flex-col gap-5 rounded-2xl border bg-background p-5 md:p-6">
        <InputField
          name="name"
          label="Name"
          placeholder="Yaniko"
          description="Text input bound with Controller."
          rules={{ required: "Name is required" }}
        />

        <SelectField name="method" label="Method" description="Select input with preset options." options={methodOptions} defaultValue="GET" />

        <MultiSelectField
          name="tags"
          label="Tags"
          description="Multiple select with searchable chips."
          options={tagOptions}
          placeholder="Pick some tags…"
        />

        <TextareaField name="description" label="Description" placeholder="Describe this request…" description="Multi-line text input." rows={3} />

        <MonacoField name="payload" label="JSON payload" description="Monaco editor with a fixed language." language="json" height="160px" />

        <MonacoWithSelectField
          name="snippet"
          label="Code snippet"
          description="Monaco editor with a language picker."
          options={["javascript", "json", "html", "css"]}
          height="160px"
        />

        <KeyValueField
          name="headers"
          label="Headers"
          description="Key/value editor with form and raw modes."
          defaultValue={[{ key: "Content-Type", value: "application/json", active: true }]}
        />

        <DateTimeRangeField name="window" label="Time window" description="Calendar range with start and end times." />

        <div className="flex justify-end gap-2 border-t pt-5">
          <FormButton variant="outline" disabled={false} onClick={async ({ form }) => form.reset()}>
            Reset
          </FormButton>
          <FormButton
            disabled={false}
            onClick={({ form }) =>
              form.handleSubmit((values) => {
                void showDialog({
                  title: "Submitted values",
                  render: () => <Code value={formatJson(values)} language="json" />,
                });
              })()
            }
          >
            Submit
          </FormButton>
        </div>
      </div>
    </HookForm>
  );
}
