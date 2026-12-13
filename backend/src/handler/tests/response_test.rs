use crate::handler::response::wrap;
use serde_json::json;

#[test]
fn wraps_success_and_error() {
    assert_eq!(wrap(true, None, [1]), json!({"success":true,"data":[1]}));
    assert_eq!(
        wrap(false, Some("failed"), ()),
        json!({"success":false,"msg":"failed"})
    );
}
