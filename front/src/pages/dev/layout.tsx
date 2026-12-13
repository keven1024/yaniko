import { Navigate, Route, Routes } from "react-router";
import Dev from "./index";
import DevForm from "./form";

export default function DevLayout() {
  if (!import.meta.env.DEV) return <Navigate to="/" replace />;

  return (
    <main className="min-w-0 flex-1 overflow-y-auto bg-background">
      <div className="mx-auto flex w-full max-w-3xl flex-col gap-6 p-6 md:p-10">
        <Routes>
          <Route index element={<Dev />} />
          <Route path="form" element={<DevForm />} />
        </Routes>
      </div>
    </main>
  );
}
