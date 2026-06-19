use axum::{
    body::Body,
    extract::Request,
    http::{HeaderMap, Method},
    middleware::Next,
    response::Response,
};
use serde_json::Value;
use std::time::Instant;

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "token",
    "secret",
    "api_key",
    "authorization",
    "auth",
    "credit_card",
    "card_number",
    "cvv",
    "ssn",
    "private_key",
];

const BODY_LOG_LIMIT: usize = 10 * 1024;

pub async fn request_log_middleware(req: Request<Body>, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let path = uri.path().to_owned();
    let query = uri.query().unwrap_or("").to_owned();
    let headers = req.headers().clone();

    let request_id = extract_header(&headers, "x-request-id");
    let user_agent = extract_header(&headers, "user-agent");

    let should_read_body = is_json_body_method(&method) && is_json_content_type(&headers);

    let (body_log, req) = if should_read_body {
        read_and_log_body(req).await
    } else {
        ("[skipped]".to_owned(), req)
    };

    tracing::info!(
        target: "http",
        method     = %method,
        path       = %path,
        query      = %query,
        request_id = %request_id,
        user_agent = %user_agent,
        body       = %body_log,
        "[request]",
    );

    let start = Instant::now();
    let response = next.run(req).await;
    let status = response.status().as_u16();
    let latency_ms = start.elapsed().as_millis();

    tracing::info!(
        target: "http",
        status     = status,
        latency_ms = latency_ms,
        request_id = %request_id,
        "[response]",
    );

    response
}

fn is_json_body_method(method: &Method) -> bool {
    matches!(*method, Method::POST | Method::PUT | Method::PATCH)
}

fn is_json_content_type(headers: &HeaderMap) -> bool {
    headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.contains("application/json"))
        .unwrap_or(false)
}

fn extract_header<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
}

async fn read_and_log_body(req: Request<Body>) -> (String, Request<Body>) {
    let (parts, body) = req.into_parts();
    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(b) => b,
        Err(_) => {
            let rebuilt = Request::from_parts(parts, Body::empty());
            return ("[read error]".to_owned(), rebuilt);
        }
    };

    let log_str = if bytes.len() > BODY_LOG_LIMIT {
        "[too large]".to_owned()
    } else {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(mut json) => {
                redact_recursive(&mut json);
                json.to_string()
            }
            Err(_) => "[invalid json]".to_owned(),
        }
    };

    let rebuilt = Request::from_parts(parts, Body::from(bytes));
    (log_str, rebuilt)
}

fn redact_recursive(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, val) in map.iter_mut() {
                let k = key.to_lowercase();
                if SENSITIVE_KEYS.iter().any(|s| k.contains(s)) {
                    *val = Value::String("[REDACTED]".to_owned());
                } else {
                    redact_recursive(val);
                }
            }
        }
        Value::Array(arr) => {
            for item in arr.iter_mut() {
                redact_recursive(item);
            }
        }
        _ => {}
    }
}
