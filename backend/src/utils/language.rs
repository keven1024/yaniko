pub const DEFAULT_LANG: &str = "en";

pub fn find_locale(lang: &str, supported_lang: Vec<String>) -> String {
    for item in lang.split(',') {
        let language = item.split(';').next().unwrap_or_default().trim();

        // 先尝试完整语言，例如 zh-CN。
        if let Some(locale) = supported_lang
            .iter()
            .find(|locale| locale.eq_ignore_ascii_case(language))
        {
            return (*locale).to_owned();
        }

        // 再尝试基础语言，例如 zh-CN -> zh。
        let base = language.split('-').next().unwrap_or(language);
        if let Some(locale) = supported_lang.iter().find(|locale| {
            locale
                .split('-')
                .next()
                .is_some_and(|locale_base| locale_base.eq_ignore_ascii_case(base))
        }) {
            return (*locale).to_owned();
        }
    }

    DEFAULT_LANG.to_owned()
}
