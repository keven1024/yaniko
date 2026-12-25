export function Logo({ showSubtitle = false }: { showSubtitle?: boolean }) {
  return (
    <div className="flex min-w-0 items-center gap-2">
      <picture className="shrink-0">
        <source srcSet="/logo.webp" type="image/webp" />
        <img src="/logo.png" alt="" className="size-8 rounded-lg" />
      </picture>
      <div className="min-w-0 transition-[opacity,transform] duration-200 group-data-[collapsible=icon]:-translate-x-2 group-data-[collapsible=icon]:opacity-0">
        <div className="truncate font-sans text-sm font-semibold tracking-[-0.02em] text-[#2F3437]">Yaniko</div>
        {showSubtitle && (
          <p className="truncate pt-0.5 font-mono text-xs uppercase tracking-[0.08em] text-[#787774]">API mock &amp; testing workspace</p>
        )}
      </div>
    </div>
  );
}
