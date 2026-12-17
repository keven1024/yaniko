import { useNavigate } from "react-router";
import { mutate } from "swr";
import ScriptForm from "./form";
import { requestScript } from "./request";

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
        const { id } = await requestScript("/script", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(changes),
        });
        void mutate("/script?limit=20");
        await navigate(`/script/${id}`, { replace: true });
      }}
    />
  );
}
