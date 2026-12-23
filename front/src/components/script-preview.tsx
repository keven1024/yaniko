import type { ComponentProps } from "react";
import { cn } from "cn";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import { CodeBlockContent, CodeBlockLine } from "@/components/ui/code-block";
import type { Script } from "@/hooks/use-app";

type ScriptPreviewProps = Pick<Script, "source"> & Pick<ComponentProps<typeof CodeBlockContent>, "className">;

export default function ScriptPreview({ source, className }: ScriptPreviewProps) {
  return (
    <CodeBlockContent
      wrap
      lineNumbers
      className={cn("h-16 overflow-hidden rounded-md border p-1 text-[0.2rem] transition-colors group-hover:border-foreground/20", className)}
    >
      {useHighlightedCode(source, "js").map((line, index) => (
        <CodeBlockLine key={index} className="mx-0 px-0 before:min-w-2 in-data-numbered:gap-x-1">
          {line}
        </CodeBlockLine>
      ))}
    </CodeBlockContent>
  );
}
