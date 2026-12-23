import { useNavigate } from "react-router";
import ScriptForm from "./form";
import { api } from "@/lib/api";
import http from "./examples/http.js?raw";
import ExampleScriptList from "./example";

export default function NewScript() {
  const navigate = useNavigate();

  return (
    <ScriptForm
      defaultValues={{ source: http.trimEnd() }}
      onSave={async (changes) => {
        const { id } = await api<{ id: string }>("/script", { method: "POST", body: changes });
        await navigate(`/script/${id}`, { replace: true });
      }}
    >
      <ExampleScriptList />
    </ScriptForm>
  );
}
