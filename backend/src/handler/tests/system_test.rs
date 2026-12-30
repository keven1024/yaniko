use crate::{
    infra::{DbResult, init_db},
    route::with_router,
};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

// 空库下三个公开系统接口均应返回成功，统计数量为零且图表为空。
#[tokio::test]
async fn public_system_routes() -> DbResult<()> {
    init_db("sqlite::memory:").await?;
    for (path, field, expected) in [
        (
            "/system/config",
            "/data/url",
            json!(crate::config::get_config().url),
        ),
        ("/system/basic", "/data/log", json!(0)),
        ("/system/chart?start_time=1&end_time=2", "/data", json!([])),
    ] {
        let response = with_router(Router::new())
            .oneshot(Request::get(path).body(Body::empty())?)
            .await?;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 65536).await?)?;
        assert_eq!(body["success"], true);
        assert_eq!(body.pointer(field), Some(&expected), "{path}");
    }
    Ok(())
}
