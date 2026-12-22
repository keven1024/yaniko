import { useNavigate } from "react-router";
import ScriptForm from "./form";
import { api } from "@/lib/api";

const source = `export default function ({ method, path, body }) {
  return {
    status: 200,
    body: [JSON.stringify({ method, path })],
  };
}`;

export default function NewScript() {
  const navigate = useNavigate();

  return (
    <ScriptForm
      defaultValues={{ source }}
      onSave={async (changes) => {
        const { id } = await api<{ id: string }>("/script", { method: "POST", body: changes });
        await navigate(`/script/${id}`, { replace: true });
      }}
    />
  );
}
