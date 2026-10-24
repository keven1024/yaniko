import { useAsync } from "react-use";
import { codeToHtml, type BundledLanguage } from "shiki";

type CodeProps = {
  value: string;
  lang: BundledLanguage;
};

export default function Code({ value, lang }: CodeProps) {
  const { loading, value: html, error } = useAsync(
    () => codeToHtml(value, { lang, themes: { 
    light: 'min-light',
    dark: 'nord',
  } }),
    [lang, value],
  );

  return (
    <div
      className=" overflow-auto [&_pre]:rounded-xl bg-muted/60 [&_pre]:p-3 [&_pre]:whitespace-pre-wrap [&_pre]:break-words [&_pre]:font-mono [&_pre]:text-xs [&_pre]:leading-5"
      dangerouslySetInnerHTML={{ __html: html ?? '' }}
    />
  );
}
