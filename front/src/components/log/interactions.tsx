import dayjs from "dayjs";
import { useTranslation } from "react-i18next";
import { ArrowDownLeft, ArrowUpRight } from "lucide-react";
import Code from "@/components/code";
import { AccordionContent, AccordionItem, AccordionTrigger } from "@/components/ui/accordion";
import {
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceDescription,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "@/components/ui/trace";

export type Interaction = {
  id: string;
  direction: "Inbound" | "Outbound";
  created_at: number;
  payload: { index: number; content: unknown };
};

export default function Interactions({ interactions }: { interactions: Interaction[] }) {
  const { t } = useTranslation();
  if (!interactions.length) return null;

  return (
    <AccordionItem value="Interactions" className="px-2 data-open:bg-transparent">
      <AccordionTrigger className="border-x-0 py-3">{t("log.detail.interactions.title", { count: interactions.length })}</AccordionTrigger>
      <AccordionContent>
        <Trace>
          {interactions.map(({ id, direction, created_at, payload: { index, content } }) => (
            <TraceCollapsible key={id}>
              <TraceCollapsibleTrigger className="py-1">
                <TraceLine>
                  <TraceIcon>{direction === "Inbound" ? <ArrowDownLeft /> : <ArrowUpRight />}</TraceIcon>
                  <TraceTitle>
                    {direction === "Inbound" ? t("log.detail.interactions.inbound") : t("log.detail.interactions.outbound")} #{index}
                  </TraceTitle>
                  <TraceDescription className="font-mono">{dayjs(created_at).format("HH:mm:ss.SSS")}</TraceDescription>
                </TraceLine>
              </TraceCollapsibleTrigger>
              <TraceCollapsibleContent>
                {typeof content === "string" ? (
                  <Code value={content} language="text" title={t("log.detail.interactions.content")} />
                ) : (
                  <Code value={JSON.stringify(content, null, 2)} language="json" title={t("log.detail.interactions.content")} />
                )}
              </TraceCollapsibleContent>
            </TraceCollapsible>
          ))}
        </Trace>
      </AccordionContent>
    </AccordionItem>
  );
}
