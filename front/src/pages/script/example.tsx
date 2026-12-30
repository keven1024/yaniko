import { useFormContext } from "react-hook-form";
import { useTranslation } from "react-i18next";
import { useAppConfig, type ScriptExample } from "@/hooks/use-app";
import ScriptPreview from "@/components/script-preview";
import http from "./examples/http.js?raw";
import sse from "./examples/sse.js?raw";
import websocket from "./examples/websocket.js?raw";
import chatCompletions from "./examples/chat-completions.js?raw";
import responses from "./examples/responses.js?raw";
import anthropic from "./examples/anthropic.js?raw";
import gemini from "./examples/gemini.js?raw";

const builtInExamples = [
  { name: "http", source: http.trimEnd() },
  { name: "SSE", source: sse.trimEnd() },
  { name: "WebSocket", source: websocket.trimEnd() },
  { name: "OpenAI Chat Completions", source: chatCompletions.trimEnd() },
  { name: "OpenAI Responses API", source: responses.trimEnd() },
  { name: "Anthropic Messages", source: anthropic.trimEnd() },
  { name: "Google Gemini", source: gemini.trimEnd() },
];

function ScriptCardItem({ name, source }: ScriptExample) {
  const { setValue } = useFormContext<{ source: string }>();

  return (
    <button
      type="button"
      className="group flex cursor-pointer items-center gap-2 rounded-lg p-2 text-left text-sm transition-colors hover:bg-muted/50 focus-visible:ring-2"
      onClick={() => setValue("source", source, { shouldDirty: true })}
    >
      <div className="w-28 shrink-0">
        <ScriptPreview source={source} className="h-10" />
      </div>
      <span className="flex-wrap text-xs py-2" title={name}>
        {name}
      </span>
    </button>
  );
}

export default function ExampleScriptList() {
  const { t } = useTranslation();
  const { data: config } = useAppConfig();

  return (
    <main className="min-w-0 space-y-3 overflow-auto p-4 lg:h-svh">
      <h2 className="text-base font-semibold">{t("script.examples.title")}</h2>
      <p className="text-sm text-muted-foreground">{t("script.examples.description")}</p>
      <div className="flex flex-col gap-2">
        {[...builtInExamples, ...(config?.script.examples ?? [])].map((example, index) => (
          <ScriptCardItem key={`${index}-${example.name}`} {...example} />
        ))}
      </div>
    </main>
  );
}
