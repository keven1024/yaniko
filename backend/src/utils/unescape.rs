use regex::Regex;

// split跳过带有反斜杠的
pub fn split_unescaped(input: &str, delimiter: char) -> impl Iterator<Item = &str> {
    let mut escaped = false;
    input.split(move |ch: char| {
        if escaped {
            escaped = false;
            return false;
        }
        if ch == '\\' {
            escaped = true;
            return false;
        }
        ch == delimiter
    })
}

// 清理参数中的反斜杠：单个反斜杠删除，两个连续反斜杠保留一个。
pub fn clean_unescape(value: &str) -> Result<String, regex::Error> {
    let re = Regex::new(r"\\{1,2}")?;
    Ok(re
        .replace_all(
            value,
            |caps: &regex::Captures| {
                if caps[0].len() == 2 { "\\" } else { "" }
            },
        )
        .into_owned())
}
