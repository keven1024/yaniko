import * as React from "react";

import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
} from "@/components/ui/sidebar";

type SidebarLink = {
  name: string;
  url: string;
  isActive?: boolean;
};

type MenuGroup = {
  name: string;
  children: SidebarLink[];
};

type SidebarItem = SidebarLink | MenuGroup

const Menu: SidebarItem[] = [
  {
    name: "Getting Started",
    children: [
      { name: "Installation", url: "#" },
      { name: "Project Structure", url: "#" },
    ],
  },
  { name: "Installation1", url: "#" },
];

function SidebarLinkItem({ data }: { data: SidebarLink }) {
  const { name, url, isActive } = data || {};
  return (
    <SidebarMenuItem>
      <SidebarMenuButton render={<a href={url} />} isActive={isActive}>
        {name}
      </SidebarMenuButton>
    </SidebarMenuItem>
  );
}

export default function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
  return (
    <Sidebar {...props}>
      <SidebarHeader>
        <div className="flex items-center gap-3 border-b border-[#EAEAEA] px-2 pb-4 pt-2">
          {/* <div className="flex size-9 shrink-0 items-center justify-center rounded-md bg-[#111111] font-mono text-sm font-semibold tracking-tight text-white">
            Y
          </div> */}
          <div className="min-w-0 transition-[opacity,transform] duration-200 group-data-[collapsible=icon]:-translate-x-2 group-data-[collapsible=icon]:opacity-0">
            <div className="truncate font-sans text-[15px] font-semibold tracking-[-0.02em] text-[#2F3437]">
              yanineko
            </div>
            <p className="truncate pt-0.5 font-mono text-[10px] uppercase tracking-[0.08em] text-[#787774]">
              API mock &amp; testing workspace
            </p>
          </div>
        </div>
      </SidebarHeader>
      <SidebarContent>
        {/* We create a SidebarGroup for each parent. */}
        {Menu.map((item) =>
          "children" in item ? (
            <SidebarGroup key={item.name}>
              <SidebarGroupLabel>{item.name}</SidebarGroupLabel>
              <SidebarGroupContent>
                <SidebarMenu>
                  {item.children.map((child) => (
                    <SidebarLinkItem key={child.name} data={child} />
                  ))}
                </SidebarMenu>
              </SidebarGroupContent>
            </SidebarGroup>
          ) : (
            <SidebarLinkItem key={item.name} data={item} />
          )
        )}
      </SidebarContent>
      <SidebarRail />
    </Sidebar>
  );
}
