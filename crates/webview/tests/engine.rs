//! A real `WKWebView` (macOS) on the main thread against a loopback HTTP server: what the tab review's platform list
//! asks for that runs without a window (tab review "Tests the first step needs"). Each step waits for the engine's
//! events by turning the main run loop; nothing leaves 127.0.0.1. Elsewhere this does nothing.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    mac::run();
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod mac {
    use myxterm_webview::{
        Config, DialogAnswer, DialogKind, Event, Origin, PinLookup, Stop, WebView,
    };
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {}

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const c_void;
        fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, ret: u8) -> i32;
    }

    fn spin(seconds: f64) {
        // SAFETY: the main thread's run loop, in its default mode, for a bounded time.
        unsafe {
            CFRunLoopRunInMode(kCFRunLoopDefaultMode, seconds, 0);
        }
    }

    fn page(title: &str, body: &str) -> String {
        format!("<!doctype html><title>{title}</title><body>{body}</body>")
    }

    fn respond(mut s: TcpStream, port: u16) {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match s.read(&mut chunk) {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        let req = String::from_utf8_lossy(&buf).to_string();
        let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
        let authed = req
            .lines()
            .any(|l| l.eq_ignore_ascii_case("authorization: basic dTpw"));
        let other = format!("http://localhost:{port}/");
        let (status, extra, body) = match path.as_str() {
            "/" => ("200 OK", String::new(), page("Home", "home")),
            "/alert" => (
                "200 OK",
                String::new(),
                page("A", "<script>alert('hi')</script>"),
            ),
            "/confirm" => (
                "200 OK",
                String::new(),
                page(
                    "C",
                    "<script>document.title = confirm('ok?') ? 'yes' : 'no'</script>",
                ),
            ),
            "/popup" => (
                "200 OK",
                String::new(),
                page("P", "<script>window.open('/x')</script>"),
            ),
            "/other" => (
                "200 OK",
                String::new(),
                page("O", &format!("<script>location = '{other}'</script>")),
            ),
            "/ssh" => (
                "200 OK",
                String::new(),
                page("S", "<script>location = 'ssh://root@192.0.2.1'</script>"),
            ),
            "/handlers" => (
                "200 OK",
                String::new(),
                page(
                    "H",
                    "<script>document.title = (window.webkit && window.webkit.messageHandlers && Object.keys(window.webkit.messageHandlers).length) ? 'handlers' : 'none'</script>",
                ),
            ),
            "/download" => (
                "200 OK",
                "Content-Disposition: attachment; filename=\"backup.cfg\"\r\n".to_string(),
                "config".to_string(),
            ),
            "/auth" if authed => ("200 OK", String::new(), page("authed", "in")),
            "/auth" => (
                "401 Unauthorized",
                "WWW-Authenticate: Basic realm=\"lab\"\r\n".to_string(),
                page("no", "no"),
            ),
            _ => ("404 Not Found", String::new(), page("404", "no")),
        };
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n",
            body.len()
        );
        let _ = s.write_all(head.as_bytes());
        let _ = s.write_all(body.as_bytes());
    }

    /// A loopback HTTPS server with a new self-signed certificate for 127.0.0.1; returns its port and the leaf DER.
    fn tls_server() -> (u16, Vec<u8>) {
        let key = rcgen::KeyPair::generate().expect("key");
        let cert = rcgen::CertificateParams::new(vec!["127.0.0.1".to_string()])
            .expect("params")
            .self_signed(&key)
            .expect("cert");
        let der = cert.der().to_vec();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let cfg = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(
                vec![cert.der().clone()],
                rustls::pki_types::PrivateKeyDer::Pkcs8(key.serialize_der().into()),
            )
            .expect("server config");
        let cfg = Arc::new(cfg);
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                let cfg = cfg.clone();
                std::thread::spawn(move || {
                    let Ok(conn) = rustls::ServerConnection::new(cfg) else {
                        return;
                    };
                    let mut tls = rustls::StreamOwned::new(conn, s);
                    let mut buf = [0u8; 4096];
                    let mut got = Vec::new();
                    while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                        match tls.read(&mut buf) {
                            Ok(0) | Err(_) => return,
                            Ok(n) => got.extend_from_slice(&buf[..n]),
                        }
                    }
                    let body = page("secure", "tls");
                    let _ = write!(
                        tls,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = tls.flush();
                    tls.conn.send_close_notify();
                    let _ = tls.flush();
                });
            }
        });
        (port, der)
    }

    struct Page {
        view: WebView,
        rx: futures_channel::mpsc::Receiver<Event>,
    }

    impl Page {
        /// Turns the run loop until `want` matches an event (others are skipped), or fails after 10 s.
        fn wait(&mut self, what: &str, mut want: impl FnMut(&Event) -> bool) -> Event {
            let end = Instant::now() + Duration::from_secs(10);
            let mut seen = Vec::new();
            while Instant::now() < end {
                spin(0.02);
                while let Ok(ev) = self.rx.try_recv() {
                    if want(&ev) {
                        return ev;
                    }
                    seen.push(ev);
                }
            }
            panic!("{what}: not seen in 10 s; saw {seen:?}");
        }
    }

    fn step(name: &str) {
        println!("engine: {name}");
    }

    pub fn run() {
        // SAFETY: AppKit's shared application, made on the main thread before any view.
        unsafe {
            let _: *mut objc2::runtime::AnyObject =
                objc2::msg_send![objc2::class!(NSApplication), sharedApplication];
        }
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = listener.local_addr().expect("addr").port();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                std::thread::spawn(move || respond(s, port));
            }
        });
        let base = format!("http://127.0.0.1:{port}");
        let home = Origin::of(&format!("{base}/")).expect("origin");
        let (view, rx) = WebView::new(Config {
            home,
            pins: Box::new(|_, _| PinLookup::None),
        })
        .expect("a web view on the main thread");
        let mut p = Page { view, rx };

        step("load, commit, finish");
        p.view.load(&format!("{base}/"));
        let c = p.wait("committed", |e| matches!(e, Event::Committed { .. }));
        assert_eq!(
            c,
            Event::Committed {
                url: format!("{base}/"),
                posted: false
            }
        );
        p.wait(
            "finished",
            |e| matches!(e, Event::Title { title } if title == "Home"),
        );
        assert_eq!(
            p.view.committed_url().as_deref(),
            Some(format!("{base}/").as_str())
        );

        step("no script message handlers (W9)");
        p.view.load(&format!("{base}/handlers"));
        p.wait(
            "handlers",
            |e| matches!(e, Event::Title { title } if title == "none"),
        );

        step("alert comes to us and waits");
        p.view.load(&format!("{base}/alert"));
        let Event::Dialog { id, kind, text } =
            p.wait("alert", |e| matches!(e, Event::Dialog { .. }))
        else {
            unreachable!()
        };
        assert_eq!((kind, text.as_str()), (DialogKind::Alert, "hi"));
        p.view.answer_dialog(id, DialogAnswer::Ok(String::new()));
        p.wait("after alert", |e| matches!(e, Event::Finished { .. }));

        step("confirm is answered by us (W7: never a silent no)");
        p.view.load(&format!("{base}/confirm"));
        let Event::Dialog { id, kind, .. } =
            p.wait("confirm", |e| matches!(e, Event::Dialog { .. }))
        else {
            unreachable!()
        };
        assert_eq!(kind, DialogKind::Confirm);
        p.view.answer_dialog(id, DialogAnswer::Ok(String::new()));
        p.wait(
            "yes",
            |e| matches!(e, Event::Title { title } if title == "yes"),
        );

        step("window.open by a script opens nothing (the engine drops it: no window, no event)");
        p.view.load(&format!("{base}/popup"));
        p.wait(
            "popup page",
            |e| matches!(e, Event::Title { title } if title == "P"),
        );
        let end = Instant::now() + Duration::from_millis(800);
        while Instant::now() < end {
            spin(0.02);
            while let Ok(ev) = p.rx.try_recv() {
                assert!(
                    !matches!(ev, Event::Stopped(Stop::NewWindow { user: true, .. })),
                    "a script's window.open is not offered as the user's: {ev:?}"
                );
            }
        }

        step("another host stops with its name");
        p.view.load(&format!("{base}/other"));
        p.wait(
            "other host",
            |e| matches!(e, Event::Stopped(Stop::OtherHost { host, .. }) if host == "localhost"),
        );

        step("a custom scheme never leaves");
        p.view.load(&format!("{base}/ssh"));
        p.wait(
            "ssh",
            |e| matches!(e, Event::Stopped(Stop::Scheme(s)) if s == "ssh"),
        );

        step("a download is refused and named");
        p.view.load(&format!("{base}/download"));
        p.wait(
            "download",
            |e| matches!(e, Event::Download { name } if name == "backup.cfg"),
        );

        step("HTTP Basic comes to us; the answer signs in");
        p.view.load(&format!("{base}/auth"));
        let Event::Auth {
            id, realm, retry, ..
        } = p.wait("auth", |e| matches!(e, Event::Auth { .. }))
        else {
            unreachable!()
        };
        assert_eq!((realm.as_str(), retry), ("lab", false));
        p.view.answer_auth(id, Some(("u", "p")));
        p.wait(
            "authed",
            |e| matches!(e, Event::Title { title } if title == "authed"),
        );

        step("a self-signed certificate: first-use card, never loaded until pinned (W4)");
        let (tport, leaf) = tls_server();
        let turl = format!("https://127.0.0.1:{tport}/");
        let pin: Rc<Cell<PinLookup>> = Rc::new(Cell::new(PinLookup::None));
        let lookup = pin.clone();
        let (view, rx) = WebView::new(Config {
            home: Origin::of(&turl).expect("origin"),
            pins: Box::new(move |h, port| {
                assert_eq!(
                    (h, port),
                    ("127.0.0.1", tport),
                    "looked up for the page's host:port"
                );
                lookup.get()
            }),
        })
        .expect("a second page");
        let mut t = Page { view, rx };
        t.view.load(&turl);
        let Event::Certificate {
            host,
            port,
            url,
            der,
            trust,
            ..
        } = t.wait("certificate", |e| matches!(e, Event::Certificate { .. }))
        else {
            unreachable!()
        };
        assert_eq!(
            (host.as_str(), port, url.as_str()),
            ("127.0.0.1", tport, turl.as_str())
        );
        assert_eq!(der, leaf, "the leaf the server sent");
        assert_eq!(trust, myxterm_webview::Trust::FirstUse);
        assert_eq!(t.view.committed_url(), None, "nothing committed");
        step("pinned: it loads");
        pin.set(PinLookup::Pinned(myxterm_webview::policy::sha256(&der)));
        t.view.load(&turl);
        t.wait(
            "secure",
            |e| matches!(e, Event::Title { title } if title == "secure"),
        );
        step("another certificate on that host:port: refused, no accept-once");
        let mut other = myxterm_webview::policy::sha256(&der);
        other[0] ^= 0xff;
        pin.set(PinLookup::Pinned(other));
        let (view, rx) = WebView::new(Config {
            home: Origin::of(&turl).expect("origin"),
            pins: {
                let p = pin.clone();
                Box::new(move |_, _| p.get())
            },
        })
        .expect("a third page");
        let mut c = Page { view, rx };
        c.view.load(&turl);
        c.wait("changed", |e| {
            matches!(
                e,
                Event::Certificate {
                    trust: myxterm_webview::Trust::Changed,
                    ..
                }
            )
        });
        drop(c);
        drop(t);

        step("a dialog left open is answered when the page goes");
        p.view.load(&format!("{base}/alert"));
        p.wait("alert again", |e| matches!(e, Event::Dialog { .. }));
        drop(p);
        spin(0.2);
        println!("engine: ok");
    }
}
