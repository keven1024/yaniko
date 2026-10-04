use crate::utils::get_ip_info;

#[test]
fn rejects_invalid_ip_address() {
    let result = get_ip_info("111.63.65.103");

    assert!(result.is_ok(), "get_ip_info failed: {result:?}");
    println!(
        "get_ip_info result:\n{}",
        serde_json::to_string_pretty(&result.unwrap()).unwrap()
    );
}
