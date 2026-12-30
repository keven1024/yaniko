export function renderI18n(locales: readonly string[], content: Record<string, string>) {
  for (const locale of locales) {
    const text = content[locale]?.trim();
    if (text) return text;
  }
}
