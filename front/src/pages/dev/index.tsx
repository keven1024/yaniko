import { ArrowRight } from "lucide-react";
import { Link } from "react-router";

export default function Dev() {
  return (
    <>
      <h1 className="text-lg font-semibold tracking-tight">Developer tools</h1>
      <Link to="form" className="flex items-center justify-between rounded-xl border p-4 text-sm font-medium hover:bg-muted">
        Field components
        <ArrowRight className="size-4" />
      </Link>
    </>
  );
}
