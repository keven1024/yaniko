import { useNavigate } from "react-router";
import { mutate } from "swr";
import ScriptForm from "./form";
import { api } from "@/lib/api";

const source = `function handle({ method, path, body }) {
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
        void mutate("/script?limit=20");
        await navigate(`/script/${id}`, { replace: true });
      }}
    />
  );
}
