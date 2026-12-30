import * as React from "react";
import { useTranslation } from "react-i18next";
import { Link, useLocation } from "react-router";
import { Activity, ArrowUpRight, House, Library, ScrollText, Terminal } from "lucide-react";
import { LanguageMenu } from "@/components/language-menu";
import { Logo } from "@/components/logo";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
  SidebarTrigger,
  useSidebar,
} from "@/components/ui/sidebar";

type SidebarLink = {
  name: string;
  url: string;
  icon: React.ComponentType<{ className?: string }>;
};

const Menu: SidebarLink[] = [
  { name: "common.sidebar.menu.overview", url: "/", icon: House },
  { name: "common.sidebar.menu.client", url: "/client", icon: Activity },
  { name: "common.sidebar.menu.library", url: "/library", icon: Library },
  { name: "common.sidebar.menu.log", url: "/log", icon: ScrollText },
  ...(import.meta.env.DEV ? [{ name: "common.sidebar.menu.dev", url: "/dev", icon: Terminal }] : []),
];

function SidebarLinkItem({ data, isActive }: { data: SidebarLink; isActive: boolean }) {
  const { name, url, icon: Icon } = data;
  const { t } = useTranslation();
  const { setOpenMobile } = useSidebar();
  return (
    <SidebarMenuItem>
      <SidebarMenuButton render={<Link to={url} onClick={() => setOpenMobile(false)} />} isActive={isActive}>
        <Icon />
        {t(name)}
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}

export default function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
  const { pathname } = useLocation();
  const { t } = useTranslation();
  const { setOpenMobile } = useSidebar();

  return (
    <Sidebar {...props}>
      <SidebarHeader>
        <div className="flex items-center gap-3 border-b border-[#EAEAEA] px-2 pb-4 pt-2">
          <Logo onClick={() => setOpenMobile(false)} />
          <SidebarTrigger className="ml-auto size-10 shrink-0 md:hidden" aria-label={t("common.sidebar.a11y.close")} />
        </div>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupContent>
            <SidebarMenu>
              {Menu.map((item) => (
                <SidebarLinkItem key={item.name} data={item} isActive={pathname === item.url || pathname.startsWith(`${item.url}/`)} />
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter className="flex-row items-center justify-between p-4">
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          <a
            href="https://github.com/keven1024/yaniko"
            target="_blank"
            rel="noopener noreferrer"
            className="flex items-center gap-1 hover:text-foreground"
          >
            <span className="font-medium text-foreground">Yaniko</span>
            <ArrowUpRight className="size-3" />
          </a>
          <span className="tabular-nums">{__APP_VERSION__}</span>
        </div>
        <LanguageMenu />
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  );
}
