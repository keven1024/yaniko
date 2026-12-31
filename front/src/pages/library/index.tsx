import { useTranslation } from "react-i18next";
import Prefixes from "./prefixes";
import Scripts from "./scripts";

export default function Library() {
  const { t } = useTranslation();
  return (
    <main className="flex min-w-0 flex-1 flex-col gap-8 overflow-y-auto p-5 md:p-8">
      <h1 className="text-2xl font-semibold tracking-tight">{t("library.title")}</h1>
      <Prefixes />
      <Scripts />
    </main>
  );
}
