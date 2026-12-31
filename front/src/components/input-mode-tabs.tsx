import { CodeXml, ListChecks } from "lucide-react";
import { useTranslation } from "react-i18next";
import { TabsList, TabsTrigger } from "@/components/ui/tabs";

export function InputModeTabs() {
  const { t } = useTranslation();
  return (
    <TabsList className="ml-auto">
      <TabsTrigger value="form">
        <ListChecks aria-hidden />
        {t("commands.mode.form")}
      </TabsTrigger>
      <TabsTrigger value="raw">
        <CodeXml aria-hidden />
        {t("commands.mode.raw")}
      </TabsTrigger>
    </TabsList>
  );
}
