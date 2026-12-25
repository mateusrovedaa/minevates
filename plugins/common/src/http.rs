//! HTTP requests from a WASM plugin that never block the server.
//!
//! API v0.2 (Pumpkin 0.3, WASI 0.3): host calls are async, so `fetch(request).await` is the whole
//! client; await it in a scheduled task, never in a blocking event handler. `start` + `Pending::poll`
//! keep the old shape for plugins that poll from a tick task: `start` runs `fetch` behind a
//! scheduler task that returns at once, and `poll` picks the answer up when it is there.
//!
//! The plugin must ask for the `http.outbound` permission in its metadata (and `network.dns`
//! for host names), and the server owner must allow them in `pumpkin.toml`.
use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::{Duration, Instant};

mod bindings {
    wit_bindgen::generate!({ path: "wit", world: "mcsv:common/http-client", generate_all });
}

use bindings::wasi::clocks::monotonic_clock;
use bindings::wasi::http::client;
use bindings::wasi::http::types::{ErrorCode, Fields, Method, Request as WasiRequest, RequestOptions, Response as WasiResponse, Scheme};
use bindings::{wit_future, wit_stream};
use wit_bindgen::StreamResult;

/// Largest response body kept; the rest of a bigger one is dropped and the request fails.
pub const MAX_BODY: usize = 512 * 1024;

pub struct Request {
    /// GET, POST, PUT, PATCH or DELETE.
    pub method: &'static str,
    /// `http://` or `https://` URL.
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Whole-request limit, connect to last byte.
    pub timeout: Duration,
    /// Largest answer taken (bytes); a bigger one fails. `MAX_BODY` unless set.
    pub max_body: usize,
    /// Do not keep the answer, only its SHA-1 and size (a file far too large to hold, like a
    /// resource pack). `max_body` still bounds how much is read.
    pub digest: bool,
}

impl Request {
    pub fn get(url: &str) -> Self {
        Self { method: "GET", url: url.to_owned(), headers: Vec::new(), body: Vec::new(), timeout: Duration::from_secs(10), max_body: MAX_BODY, digest: false }
    }

    pub fn post_json(url: &str, json: String) -> Self {
        Self {
            method: "POST",
            url: url.to_owned(),
            headers: vec![("content-type".into(), "application/json".into())],
            body: json.into_bytes(),
            timeout: Duration::from_secs(10),
            max_body: MAX_BODY,
            digest: false,
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// Empty for a `digest` request.
    pub body: Vec<u8>,
    /// Bytes of the answer (also when only the digest was kept).
    pub size: u64,
    /// SHA-1 of the answer, for a `digest` request.
    pub digest: Option<[u8; 20]>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// First header with this name (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

/// Scheme, authority and path of a URL. Plain parsing: no userinfo, no fragments.
pub fn split_url(url: &str) -> Option<(bool, &str, &str)> {
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else {
        (false, url.strip_prefix("http://")?)
    };
    let (authority, path) = match rest.find(['/', '?']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains(['@', ' ', '#']) {
        return None;
    }
    Some((https, authority, path))
}

/// Send a request and wait for the whole answer, for `request.timeout` at most.
pub async fn fetch(request: Request) -> Result<Response, String> {
    // The host's three timeouts each bound one wait, so a byte every few seconds never ends:
    // this clock covers the whole request, and dropping `send` closes the connection.
    let nanos = request.timeout.as_nanos().min(u128::from(u64::MAX)) as u64;
    let mut answer = pin!(send(request, nanos));
    let mut clock = pin!(monotonic_clock::wait_for(nanos));
    std::future::poll_fn(|cx| match answer.as_mut().poll(cx) {
        Poll::Ready(v) => Poll::Ready(v),
        Poll::Pending => clock.as_mut().poll(cx).map(|()| Err("timeout".into())),
    })
    .await
}

async fn send(request: Request, nanos: u64) -> Result<Response, String> {
    let (https, authority, path) = split_url(&request.url).ok_or("bad url")?;
    let method = match request.method {
        "GET" => Method::Get,
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "PATCH" => Method::Patch,
        "DELETE" => Method::Delete,
        other => return Err(format!("method {other}")),
    };
    let mut entries: Vec<(String, Vec<u8>)> = request.headers.iter().map(|(k, v)| (k.clone(), v.as_bytes().to_vec())).collect();
    if !request.body.is_empty() {
        entries.push(("content-length".into(), request.body.len().to_string().into_bytes()));
    }
    let fields = Fields::from_list(&entries).map_err(|e| format!("header: {e:?}"))?;
    let options = RequestOptions::new();
    let _ = options.set_connect_timeout(Some(nanos));
    let _ = options.set_first_byte_timeout(Some(nanos));
    let _ = options.set_between_bytes_timeout(Some(nanos));
    let (mut body_tx, body_rx) = wit_stream::new::<u8>();
    // Dropped unwritten: the default (no trailers) is sent
    let (_trailers_tx, trailers_rx) = wit_future::new::<Result<Option<Fields>, ErrorCode>>(|| Ok(None));
    let (out, _sent) = WasiRequest::new(fields, Some(body_rx), trailers_rx, Some(options));
    out.set_method(&method).map_err(|()| "method")?;
    out.set_scheme(Some(&if https { Scheme::Https } else { Scheme::Http })).map_err(|()| "scheme")?;
    out.set_authority(Some(authority)).map_err(|()| "authority")?;
    out.set_path_with_query(Some(if path.starts_with('?') { "/" } else { path })).map_err(|()| "path")?;

    // The host reads the body while it sends, so write it and wait for the answer together
    let body = request.body;
    let write = async move {
        body_tx.write_all(body).await;
    };
    let (answer, ()) = join(client::send(out), write).await;
    let response = answer.map_err(|e| format!("{e:?}"))?;
    let status = response.get_status_code();
    let headers = response.get_headers().copy_all().into_iter().map(|(k, v)| (k, String::from_utf8_lossy(&v).into_owned())).collect();
    let (_done_tx, done_rx) = wit_future::new::<Result<(), ErrorCode>>(|| Ok(()));
    let (mut stream, _trailers) = WasiResponse::consume_body(response, done_rx);
    let (mut buf, mut size) = (Vec::new(), 0u64);
    let mut hasher = request.digest.then(crate::sha1::Sha1::new);
    loop {
        let (result, chunk) = stream.read(Vec::with_capacity(64 * 1024)).await;
        size += chunk.len() as u64;
        if size > request.max_body as u64 {
            return Err("response too large".into());
        }
        match hasher.as_mut() {
            Some(h) => h.update(&chunk),
            None => buf.extend_from_slice(&chunk),
        }
        if !matches!(result, StreamResult::Complete(_)) {
            break;
        }
    }
    Ok(Response { status, headers, body: buf, size, digest: hasher.map(crate::sha1::Sha1::finish) })
}

/// Both futures to the end, polled in turn (no executor crate needed for this one join).
async fn join<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut ra, mut rb) = (None, None);
    std::future::poll_fn(|cx| {
        if ra.is_none()
            && let Poll::Ready(v) = a.as_mut().poll(cx)
        {
            ra = Some(v);
        }
        if rb.is_none()
            && let Poll::Ready(v) = b.as_mut().poll(cx)
        {
            rb = Some(v);
        }
        if ra.is_some() && rb.is_some() { Poll::Ready((ra.take().unwrap(), rb.take().unwrap())) } else { Poll::Pending }
    })
    .await
}

/// A request on its way, for plugins that poll from a tick task. Dropping it ignores the answer
/// (the request itself still runs to its end).
pub struct Pending {
    slot: Arc<Mutex<Option<Result<Response, String>>>>,
    deadline: Instant,
}

/// Send a request in a scheduler task. Returns straight away; the answer comes through `Pending::poll`.
pub fn start(request: Request) -> Result<Pending, String> {
    split_url(&request.url).ok_or("bad url")?;
    let deadline = Instant::now() + request.timeout;
    let slot = Arc::new(Mutex::new(None));
    let out = Arc::clone(&slot);
    // The host holds one lock for every plugin until the task returns, so the wait is left
    // running behind it: awaiting here froze the other plugins for the whole request.
    pumpkin_plugin_api::scheduler::schedule_delayed_task(0, move |_server| async move {
        wit_bindgen::spawn_local(async move {
            let result = fetch(request).await;
            *out.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(result);
        });
    });
    Ok(Pending { slot, deadline })
}

impl Pending {
    /// `None` while the request is still under way. Never waits.
    pub fn poll(&mut self) -> Option<Result<Response, String>> {
        let got = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if got.is_none() && Instant::now() > self.deadline {
            return Some(Err("timeout".into()));
        }
        got
    }
}
