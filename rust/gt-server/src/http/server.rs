//! The HTTP server of `http.ts`: security headers, Host/Origin and bearer checks, and the routes.

use std::convert::Infallible;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use gt_net::json_out::stringify;
use gt_net::metrics::format_prometheus;
use http_body_util::BodyExt;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, Version};
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::net::TcpListener;

use super::guards::{allowed_list, authorized, validate_host, validate_origin};
use super::headers::Headers;
use super::health;
use super::mcp::Endpoint;
use super::request::{MAX_BODY, McpRequest, ReqBody};
use super::response::McpReply;
use crate::host::Host;
use crate::jsonrpc::http_error_body;

mod out;

use out::{Body, Out, empty, from_reply, latin1, out};

const SECURITY: [(&str, &str); 7] = [
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "no-referrer"),
    ("content-security-policy", "default-src 'none'; frame-ancestors 'none'"),
    ("cross-origin-opener-policy", "same-origin"),
    ("cross-origin-resource-policy", "same-origin"),
    ("x-dns-prefetch-control", "off"),
];

/// Node's http.Server defaults: headersTimeout 60 s, requestTimeout 300 s.
const HEADERS_TIMEOUT: Duration = Duration::from_secs(60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

pub struct Options {
    /// Hostnames accepted in Host and Origin besides loopback; `None` turns the Host check off (Origin stays on).
    pub allowed_hosts: Option<Vec<String>>,
    /// `GT_AUTH_TOKEN`: unset leaves the server open.
    pub token: Option<String>,
}

pub struct App {
    endpoint: Endpoint,
    options: Options,
}

impl App {
    pub fn new(host: Arc<dyn Host>, options: Options, stateful: bool) -> Arc<Self> {
        Arc::new(App { endpoint: Endpoint::new(host, stateful), options })
    }

    pub fn close(&self) {
        self.endpoint.close();
    }
}

/// The 403 reason of the DNS-rebinding and cross-site guard, or None when the request may proceed.
fn rejected(headers: &Headers, allowed_hosts: Option<&[String]>) -> Option<String> {
    let extra = allowed_hosts.unwrap_or_default();
    if allowed_hosts.is_some()
        && let Err(message) = validate_host(headers.get("host").as_deref(), &allowed_list(extra))
    {
        return Some(message);
    }
    validate_origin(headers.get("origin").as_deref(), &allowed_list(extra)).err()
}

async fn read_body(mut body: Incoming, declared: Option<f64>) -> Result<ReqBody, ()> {
    if declared.is_some_and(|n| n > MAX_BODY as f64) {
        return Ok(ReqBody::TooLarge);
    }
    let mut buf = Vec::new();
    while let Some(frame) = body.frame().await {
        let Ok(data) = frame.map_err(|_| ())?.into_data() else {
            continue;
        };
        if buf.len() + data.len() > MAX_BODY {
            return Ok(ReqBody::TooLarge);
        }
        buf.extend_from_slice(&data);
    }
    Ok(ReqBody::Bytes(buf))
}

async fn serve_mcp(app: &App, method: String, headers: Headers, body: Incoming) -> Out {
    let body = if method == "POST" {
        let declared = headers.get("content-length").map(|v| v.trim().parse::<f64>().unwrap_or(f64::NAN));
        match tokio::time::timeout(REQUEST_TIMEOUT, read_body(body, declared)).await {
            Ok(Ok(b)) => b,
            Ok(Err(())) => {
                return from_reply(McpReply::plain_error(400, -32700, "Parse error: the request body could not be read"));
            }
            // Node answers 408 and closes when a request is not complete within requestTimeout.
            Err(_) => return out(408, &[("connection", "close")], None),
        }
    } else {
        ReqBody::Bytes(Vec::new())
    };
    from_reply(app.endpoint.fetch(McpRequest { method, headers, body }).await)
}

async fn route(app: &App, req: Request<Incoming>) -> Out {
    let (parts, body) = req.into_parts();
    let headers = Headers::new(parts.headers.iter().map(|(k, v)| (k.as_str().to_string(), latin1(v.as_bytes()))));
    if let Some(reason) = rejected(&headers, app.options.allowed_hosts.as_deref()) {
        return out(403, &[("content-type", "application/json")], Some(http_error_body(-32000, &reason)));
    }
    if !authorized(headers.get("authorization").as_deref(), app.options.token.as_deref()) {
        let unauthorized = stringify(&serde_json::json!({"error": "Unauthorized"}));
        return out(401, &[("content-type", "application/json"), ("www-authenticate", "Bearer")], Some(unauthorized));
    }
    let method = parts.method.as_str().to_string();
    let url = parts.uri.path_and_query().map_or_else(|| parts.uri.path(), |p| p.as_str());
    match (method.as_str(), url) {
        ("POST" | "GET" | "DELETE", "/mcp") => serve_mcp(app, method, headers, body).await,
        ("GET", "/health") => out(200, &[("content-type", "application/json")], Some(health::payload().await)),
        ("GET", "/metrics") => out(200, &[("content-type", "text/plain; version=0.0.4; charset=utf-8")], Some(format_prometheus())),
        _ => out(404, &[], None),
    }
}

fn build(out: Out, extra: &[(&str, &str)]) -> Response<Body> {
    let mut builder = Response::builder().status(out.status);
    for (name, value) in SECURITY.iter().copied().chain(extra.iter().copied()) {
        builder = builder.header(name, value);
    }
    for (name, value) in &out.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    builder.body(out.body).unwrap_or_else(|_| Response::new(empty()))
}

async fn handle(app: Arc<App>, req: Request<Incoming>) -> Result<Response<Body>, Infallible> {
    // Node's parser answers an HTTP/1.1 request without Host before any handler runs.
    if req.version() == Version::HTTP_11 && !req.headers().contains_key("host") {
        let mut response = Response::new(empty());
        *response.status_mut() = hyper::StatusCode::BAD_REQUEST;
        response.headers_mut().insert("connection", hyper::header::HeaderValue::from_static("close"));
        return Ok(response);
    }
    Ok(build(route(&app, req).await, &[]))
}

/// Accept connections until `stop` resolves, then close the endpoint.
pub async fn serve(listener: TcpListener, app: Arc<App>, stop: impl Future<Output = ()>) {
    tokio::pin!(stop);
    loop {
        tokio::select! {
            () = &mut stop => break,
            accepted = listener.accept() => {
                let Ok((stream, _)) = accepted else {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                    continue;
                };
                let app = app.clone();
                tokio::spawn(async move {
                    let service = service_fn(move |req| handle(app.clone(), req));
                    // hyper's header timer also runs while a keep-alive connection waits for its next request.
                    let _ = http1::Builder::new()
                        .timer(TokioTimer::new())
                        .header_read_timeout(HEADERS_TIMEOUT)
                        .serve_connection(TokioIo::new(stream), service)
                        .await;
                });
            }
        }
    }
    app.close();
}
