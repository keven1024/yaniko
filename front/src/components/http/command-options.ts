import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { CommandOptions } from "@/components/command-view";
import { InputField, MonacoWithSelectField, SelectField } from "@/components/field";
import { splitUnescaped } from "@/utils/command";

export function useCmdOptions(): CommandOptions[] {
  const { t } = useTranslation();

  return useMemo(
    () => [
      {
        label: "status",
        prefix: ["c", "code"],
        Fields: [
          {
            com: InputField,
            key: "value",
            label: t("commands.options.status.valueLabel"),
            rules: {
              required: t("commands.options.status.required"),
              validate: (value) => {
                const status = Number(value);
                return Number.isInteger(status) && status >= 200 && status <= 599 ? true : t("commands.options.status.invalid");
              },
            },
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.status.desc"),
      },
      {
        label: "header",
        prefix: ["h", "header"],
        Fields: [
          {
            com: InputField,
            key: "key",
            label: t("commands.options.header.keyLabel"),
            placeholder: "Content-Type",
            rules: { required: t("commands.options.header.keyRequired") },
          },
          {
            com: InputField,
            key: "value",
            label: t("commands.options.header.valueLabel"),
            placeholder: "application/json",
            rules: { required: t("commands.options.header.valueRequired") },
          },
        ],
        cmdToForm: (cmd) => {
          const [, key, ...value] = splitUnescaped(cmd, ":");
          return { key: key ?? "", value: value.join(":") };
        },
        formToCmd: (values, command) => `${command}:${values.key ?? ""}:${values.value ?? ""}`,
        desc: t("commands.options.header.desc"),
      },
      {
        label: "body",
        prefix: ["b", "body"],
        Fields: [
          {
            com: MonacoWithSelectField,
            key: "value",
            label: t("commands.options.body.valueLabel"),
            options: ["json", "javascript", "html", "css", "plaintext"],
            height: "260px",
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.body.desc"),
      },
      {
        label: "delay",
        prefix: ["d", "delay"],
        Fields: [
          {
            com: InputField,
            key: "value",
            label: t("commands.options.delay.valueLabel"),
            placeholder: "1 or 1:2:3",
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.delay.desc"),
      },
      {
        label: "abort",
        prefix: ["a", "abort"],
        Fields: [
          {
            com: InputField,
            key: "value",
            label: t("commands.options.abort.valueLabel"),
            placeholder: "0",
            rules: {
              validate: (value) => {
                if (!value) return true;
                const seconds = Number(value);
                return (seconds >= 0 && seconds <= 120) || t("commands.options.abort.invalid");
              },
            },
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: ({ value }, command) => (value ? `${command}:${value}` : command),
        desc: t("commands.options.abort.desc"),
      },
      {
        label: "encoding",
        prefix: ["e", "encoding"],
        Fields: [
          {
            com: SelectField,
            key: "value",
            label: t("commands.options.encoding.valueLabel"),
            options: ["gzip", "deflate", "br", "zstd", "identity", "none"].map((value) => ({ value, label: value })),
            rules: { required: t("commands.options.encoding.required") },
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.encoding.desc"),
      },
      {
        label: "script",
        prefix: ["s", "script"],
        Fields: [
          {
            com: InputField,
            key: "value",
            label: t("commands.options.script.valueLabel"),
            rules: { required: t("commands.options.script.required") },
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":")[1] }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.script.desc"),
      },
      {
        label: "stream",
        prefix: ["stream"],
        desc: t("commands.options.stream.desc"),
      },
      {
        label: "sse",
        prefix: ["sse"],
        desc: t("commands.options.sse.desc"),
      },
      {
        label: "keepalive",
        prefix: ["ka", "keepalive"],
        Fields: [
          {
            com: InputField,
            key: "value",
            label: t("commands.options.keepalive.valueLabel"),
            placeholder: "15",
            rules: {
              required: t("commands.options.keepalive.required"),
              validate: (value) => {
                const seconds = Number(value);
                return String(value).trim() && seconds >= 0 && seconds <= 120 ? true : t("commands.options.keepalive.invalid");
              },
            },
          },
        ],
        cmdToForm: (cmd) => ({ value: splitUnescaped(cmd, ":").slice(1).join(":") }),
        formToCmd: (values, command) => `${command}:${values.value ?? ""}`,
        desc: t("commands.options.keepalive.desc"),
      },
    ],
    [t],
  );
}
