import dayjs from "dayjs";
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
  if (!interactions.length) return null;

  return (
    <AccordionItem value="Interactions" className="px-2 data-open:bg-transparent">
      <AccordionTrigger className="border-x-0 py-3">Interactions ({interactions.length})</AccordionTrigger>
      <AccordionContent>
        <Trace>
          {interactions.map(({ id, direction, created_at, payload: { index, content } }) => (
            <TraceCollapsible key={id}>
              <TraceCollapsibleTrigger className="py-1">
                <TraceLine>
                  <TraceIcon>{direction === "Inbound" ? <ArrowDownLeft /> : <ArrowUpRight />}</TraceIcon>
                  <TraceTitle>
                    {direction} #{index}
                  </TraceTitle>
                  <TraceDescription className="font-mono">{dayjs(created_at).format("HH:mm:ss.SSS")}</TraceDescription>
                </TraceLine>
              </TraceCollapsibleTrigger>
              <TraceCollapsibleContent>
                {typeof content === "string" ? (
                  <Code value={content} language="text" title="Content" />
                ) : (
                  <Code value={JSON.stringify(content, null, 2)} language="json" title="Content" />
                )}
              </TraceCollapsibleContent>
            </TraceCollapsible>
          ))}
        </Trace>
      </AccordionContent>
    </AccordionItem>
  );
}
