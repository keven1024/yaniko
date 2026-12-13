import { CodeXml, ListChecks } from "lucide-react";
import { TabsList, TabsTrigger } from "@/components/ui/tabs";

export function InputModeTabs() {
  return (
    <TabsList className="ml-auto" aria-label="Input mode">
      <TabsTrigger value="form">
        <ListChecks aria-hidden />
        Form
      </TabsTrigger>
      <TabsTrigger value="raw">
        <CodeXml aria-hidden />
        Raw
      </TabsTrigger>
    </TabsList>
  );
}
