//! The connection phases of the stdio engine: opening, probing and pinned.

use serde_json::{Value, json};

use super::negotiate::{Opening, classify_opening, listen_reply, unsupported, valid_claim};
use super::{Engine, Phase, Step, transport_error};
use crate::core::Era;
use crate::jsonrpc::{INVALID_PARAMS, RpcError, error_line};
use crate::message::Msg;

impl Engine {
    fn listen(&mut self, step: &mut Step, id: &Value, params: Option<&Value>) {
        let at = self.clock;
        let (Ok(line) | Err(line)) = listen_reply(id, params);
        self.ready(step, at, id, line);
    }

    pub(super) fn connect(&mut self, era: Era, probe: bool) {
        let server = self.server();
        self.phase = match (era, probe) {
            (Era::Legacy, _) => Phase::Pinned(Era::Legacy, server),
            (Era::Modern, true) => Phase::Probe(server),
            (Era::Modern, false) => Phase::Pinned(Era::Modern, server),
        };
    }

    pub(super) fn pinned(&mut self, era: Era, msg: Msg, step: &mut Step) {
        if let Msg::Request { id, method, params } = &msg {
            if era == Era::Modern && method == "initialize" && !valid_claim(params.as_ref()) {
                let asked = params.as_ref().and_then(|p| p["protocolVersion"].as_str());
                let e = unsupported(asked);
                step.logs.push(transport_error(format!(
                    "Error: Rejected 2025-era request on a modern-only stdio connection (modern-only-missing-envelope): {}",
                    e.message
                )));
                let at = self.clock;
                self.ready(step, at, id, error_line(id, &e));
                self.clock += 1;
                return;
            }
            if era == Era::Modern && method == "subscriptions/listen" {
                self.listen(step, id, params.as_ref());
                self.clock += 1;
                return;
            }
        }
        self.deliver(era, msg, step);
    }

    pub(super) fn opening(&mut self, msg: Msg, step: &mut Step) {
        let (method, params, id) = match &msg {
            Msg::Request { id, method, params } => (method.clone(), params.clone(), Some(id.clone())),
            Msg::Notification { method, params } => (method.clone(), params.clone(), None),
            Msg::Response => {
                step.logs
                    .push(transport_error("Error: Discarded a JSON-RPC response received before the connection negotiated an era".into()));
                return;
            }
        };
        let at = self.clock;
        match classify_opening(&method, params.as_ref()) {
            Opening::Invalid(key, problem) => {
                let detail = format!("Invalid _meta envelope for protocol revision 2026-07-28: {key}: {problem}");
                match id {
                    Some(id) => {
                        let e = RpcError::new(INVALID_PARAMS, detail).with_data(json!({"envelope": {"key": key, "problem": problem}}));
                        self.ready(step, at, &id, error_line(&id, &e));
                    }
                    None => step.logs.push(transport_error(format!("Error: Discarded a notification with a malformed envelope: {detail}"))),
                }
            }
            Opening::Unsupported(requested) => match id {
                Some(id) => {
                    let e = unsupported(Some(&requested));
                    step.logs.push(transport_error(format!("ProtocolError: {}", e.message)));
                    self.ready(step, at, &id, error_line(&id, &e));
                }
                None => step
                    .logs
                    .push(transport_error(format!("Error: Discarded a notification claiming unsupported protocol revision {requested}"))),
            },
            Opening::Modern => self.open_modern(msg, &method, step),
            Opening::Legacy => {
                if let Phase::Probe(_) = self.phase {
                    self.phase = Phase::Opening;
                }
                self.connect(Era::Legacy, false);
                self.deliver(Era::Legacy, msg, step);
            }
        }
    }

    pub(super) fn open_modern(&mut self, msg: Msg, method: &str, step: &mut Step) {
        let request = matches!(msg, Msg::Request { .. });
        match (&self.phase, request && method == "server/discover") {
            (Phase::Probe(_), true) => {}
            (Phase::Probe(_), false) if !request => {}
            (Phase::Probe(_), false) => {
                if let Phase::Probe(s) = std::mem::replace(&mut self.phase, Phase::Closed) {
                    self.phase = Phase::Pinned(Era::Modern, s);
                }
            }
            (_, probe) => self.connect(Era::Modern, probe),
        }
        if let Msg::Request { id, method, params } = &msg
            && method == "subscriptions/listen"
        {
            self.listen(step, id, params.as_ref());
            self.clock += 1;
            return;
        }
        self.deliver(Era::Modern, msg, step);
    }
}
