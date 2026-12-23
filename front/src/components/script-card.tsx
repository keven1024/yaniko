import type { ComponentProps, ElementType } from "react";
import { cn } from "cn";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import { CodeBlockContent, CodeBlockLine } from "@/components/ui/code-block";
import type { Script } from "@/hooks/use-app";

type ScriptCardProps<T extends ElementType> = Script & { com?: T } & Omit<ComponentProps<T>, keyof Script | "children">;

export default function ScriptCard<T extends ElementType = "button">({ com, id, name, source, className, ...rest }: ScriptCardProps<T>) {
  const Com: ElementType = com ?? "button";

  return (
    <Com
      aria-label={name || id}
      className={cn(
        "group flex w-32 cursor-pointer flex-col gap-1 rounded-lg p-2 text-left transition-colors hover:bg-muted/50 focus-visible:ring-2 focus-visible:outline-none",
        className,
      )}
      {...rest}
    >
      <CodeBlockContent
        wrap
        lineNumbers
        className="h-16 overflow-hidden rounded-md border p-1 text-[0.2rem] transition-colors group-hover:border-foreground/20"
      >
        {lines.map((line, index) => (
          <CodeBlockLine key={index} className="mx-0 px-0 before:min-w-2 in-data-numbered:gap-x-1">
            {line}
          </CodeBlockLine>
        ))}
      </CodeBlockContent>
      <div className="w-full truncate text-center text-xs transition-colors group-hover:text-foreground" title={id}>
        {name || id}
      </div>
    </Com>
  );
}

function ScriptPreview({ source }: Pick<Script, "source">) {
  return (
    <CodeBlockContent
      wrap
      lineNumbers
      className="max-h-16 overflow-hidden rounded-md border p-1 text-[0.2rem] transition-colors group-hover:border-foreground/20"
    >
      {useHighlightedCode(source, "js").map((line, index) => (
        <CodeBlockLine key={index} className="mx-0 px-0 before:min-w-2 in-data-numbered:gap-x-1">
          {line}
        </CodeBlockLine>
      ))}
    </CodeBlockContent>
  );
}
