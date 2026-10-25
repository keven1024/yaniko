use crate::utils::unescape::{clean_unescape, split_unescaped};

#[test]
fn happy_path() {
    let parts: Vec<_> = split_unescaped("a:b:c", ':').collect();
    assert_eq!(parts, vec!["a", "b", "c"]);
}

// 测试\: 和 \\: 的场景
#[test]
fn handles_escaped_delimiters_and_backslashes() {
    let parts: Vec<_> = split_unescaped(r"a\:b\\:c", ':').collect();
    assert_eq!(parts, vec![r"a\:b\\", "c"]);
}

#[test]
fn unescapes_args_with_mixed_backslashes() {
    let args: Vec<String> = [r"a\b", r"a\\b", "plain"]
        .into_iter()
        .map(clean_unescape)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(args, vec!["ab", r"a\b", "plain"]);
}
