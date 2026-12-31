import type { ComponentProps } from "react";
import { CircleDashed } from "lucide-react";

export default function EmptyState(props: ComponentProps<"p">) {
  return (
    <div className="flex h-full min-h-0 flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
      <CircleDashed className="size-5 text-muted-foreground/60" />
      <p className="text-xs text-muted-foreground" {...props} />
    </div>
  );
}
