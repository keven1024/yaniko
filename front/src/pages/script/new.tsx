import { useNavigate } from "react-router";
import ScriptForm from "./form";
import { api } from "@/lib/api";
import Example from "./example";
import { examples } from "./examples";

export default function NewScript() {
  const navigate = useNavigate();

  return (
    <ScriptForm
      defaultValues={{ source: examples[0].source }}
      onSave={async (changes) => {
        const { id } = await api<{ id: string }>("/script", { method: "POST", body: changes });
        await navigate(`/script/${id}`, { replace: true });
      }}
    >
      <Example />
    </ScriptForm>
  );
}
