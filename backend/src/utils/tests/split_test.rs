use crate::utils::split::split_unescaped;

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
