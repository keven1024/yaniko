import type { ComponentProps } from "react";
import { Link } from "react-router";

export function LogoImage(props: Omit<ComponentProps<"img">, "src">) {
  return (
    <picture className="shrink-0">
      <source srcSet="/logo.webp" type="image/webp" />
      <img src="/logo.png" alt="" {...props} />
    </picture>
  );
}

export function Logo(props: Omit<ComponentProps<typeof Link>, "to" | "children">) {
  return (
    <Link to="/" className="flex min-w-0 items-center gap-2" {...props}>
      <LogoImage className="size-8 rounded-lg" />
      <div className="min-w-0 transition-[opacity,transform] duration-200 group-data-[collapsible=icon]:-translate-x-2 group-data-[collapsible=icon]:opacity-0">
        <div className="truncate font-sans text-sm font-semibold tracking-[-0.02em] text-[#2F3437]">Yaniko</div>
      </div>
    </Link>
  );
}
