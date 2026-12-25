import * as React from "react";
import { Link, useLocation } from "react-router";
import { Activity, Cable, House, Library, ScrollText, Terminal } from "lucide-react";
import { Logo } from "@/components/logo";

import {
  Sidebar,
  SidebarContent,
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
  { name: "Overview", url: "/", icon: House },
  { name: "HTTP", url: "/http", icon: Activity },
  { name: "WebSocket", url: "/websocket", icon: Cable },
  { name: "Library", url: "/library", icon: Library },
  { name: "Log", url: "/log", icon: ScrollText },
  ...(import.meta.env.DEV ? [{ name: "Dev", url: "/dev", icon: Terminal }] : []),
];

function SidebarLinkItem({ data, isActive }: { data: SidebarLink; isActive: boolean }) {
  const { name, url, icon: Icon } = data;
  const { setOpenMobile } = useSidebar();
  return (
    <SidebarMenuItem>
      <SidebarMenuButton render={<Link to={url} onClick={() => setOpenMobile(false)} />} isActive={isActive}>
        <Icon />
        {name}
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}

export default function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
  const { pathname } = useLocation();
  const { setOpenMobile } = useSidebar();

  return (
    <Sidebar {...props}>
      <SidebarHeader>
        <div className="flex items-center gap-3 border-b border-[#EAEAEA] px-2 pb-4 pt-2">
          <Logo onClick={() => setOpenMobile(false)} />
          <SidebarTrigger className="ml-auto size-10 shrink-0 md:hidden" aria-label="Close sidebar" />
        </div>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          {/* <SidebarGroupLabel>Workspace</SidebarGroupLabel> */}
          <SidebarGroupContent>
            <SidebarMenu>
              {Menu.map((item) => (
                <SidebarLinkItem key={item.name} data={item} isActive={pathname === item.url || pathname.startsWith(`${item.url}/`)} />
              ))}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>
      <SidebarRail />
    </Sidebar>
  );
}
