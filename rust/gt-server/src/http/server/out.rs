//! Reply shapes of the HTTP server: a plain response or the endpoint's reply with lowercase sorted headers.

use std::convert::Infallible;

use bytes::Bytes;
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt, Empty, Full, StreamBody};
use hyper::body::Frame;

use crate::http::response::{Body as ReplyBody, McpReply};

pub(super) type Body = UnsyncBoxBody<Bytes, Infallible>;

pub(super) struct Out {
    pub(super) status: u16,
    pub(super) headers: Vec<(String, String)>,
    pub(super) body: Body,
}

pub(super) fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| char::from(*b)).collect()
}

fn full(text: String) -> Body {
    Full::new(Bytes::from(text.into_bytes())).boxed_unsync()
}

pub(super) fn empty() -> Body {
    Empty::<Bytes>::new().boxed_unsync()
}

pub(super) fn out(status: u16, headers: &[(&str, &str)], body: Option<String>) -> Out {
    let headers = headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Out { status, headers, body: body.map_or_else(empty, full) }
}

/// A reply of the endpoint the way `Object.fromEntries(response.headers)` writes it: lowercase names, sorted.
pub(super) fn from_reply(reply: McpReply) -> Out {
    let mut headers: Vec<(String, String)> = reply.headers.into_iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
    headers.sort_by(|a, b| a.0.cmp(&b.0));
    let body = match reply.body {
        ReplyBody::Empty => empty(),
        ReplyBody::Full(bytes) => Full::new(Bytes::from(bytes)).boxed_unsync(),
        ReplyBody::Stream(rx) => {
            let frames = futures::stream::unfold(rx, |mut rx| async move {
                rx.recv().await.map(|chunk| (Ok::<_, Infallible>(Frame::data(Bytes::from(chunk))), rx))
            });
            StreamBody::new(frames).boxed_unsync()
        }
    };
    Out { status: reply.status, headers, body }
}
