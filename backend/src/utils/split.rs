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
