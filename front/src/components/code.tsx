import { useTranslation } from "react-i18next";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockLine,
  CodeBlockTitle,
} from "@/components/ui/code-block";

type CodeProps = {
  value: string;
  language: string;
  title?: string;
};

export default function Code({ value, language, title }: CodeProps) {
  const { t } = useTranslation();
  const lines = useHighlightedCode(value, language);
  const codeTitle = title ?? t("common.code");

  return (
    <CodeBlock size="sm">
      <CodeBlockHeader>
        <CodeBlockTitle>
          {codeTitle}
          {language !== "text" && <span className="ms-2 font-mono text-xs font-normal uppercase text-muted-foreground">{language}</span>}
        </CodeBlockTitle>
        <CodeBlockActions>
          <CodeBlockCopyButton value={value} />
        </CodeBlockActions>
      </CodeBlockHeader>
      <CodeBlockContent wrap lineNumbers className="max-h-80">
        {lines.map((line, index) => (
          <CodeBlockLine key={index}>{line}</CodeBlockLine>
        ))}
      </CodeBlockContent>
    </CodeBlock>
  );
}
