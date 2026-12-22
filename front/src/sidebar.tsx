import * as React from "react";
import { Link, useLocation } from "react-router";
import { Activity, Cable, House, Library, ScrollText, Terminal } from "lucide-react";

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

  return (
    <Sidebar {...props}>
      <SidebarHeader>
        <div className="flex items-center gap-3 border-b border-[#EAEAEA] px-2 pb-4 pt-2">
          {/* <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-[#111111] font-mono text-sm font-semibold tracking-tight text-white">
            Y
          </div> */}
          <div className="min-w-0 transition-[opacity,transform] duration-200 group-data-[collapsible=icon]:-translate-x-2 group-data-[collapsible=icon]:opacity-0">
            <div className="truncate font-sans text-sm font-semibold tracking-[-0.02em] text-[#2F3437]">Yaniko</div>
            <p className="truncate pt-0.5 font-mono text-xs uppercase tracking-[0.08em] text-[#787774]">API mock &amp; testing workspace</p>
          </div>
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
