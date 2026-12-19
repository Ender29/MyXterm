//! The macOS page: a `WKWebView` (a subclass that trims its context menu) with one delegate object for navigation
//! and UI, made through the Objective-C runtime as GPUI's `native_view` example does. All of this crate's `unsafe`
//! is here; each block says why it holds.
//!
//! WebKit is opened with `dlopen` when the first page is made, so nothing of the engine loads at start (W14).
//! Every callback arrives on the main thread. Completion handlers WebKit gives us are kept until the tab answers
//! and are always called: on answer, on a full event queue (cancel), and when the page is dropped (cancel).

#![allow(unsafe_code)]

use crate::policy::{self, Nav, NavState, Origin, Stop, Target, Trust};
use crate::{Config, Denied, DialogAnswer, DialogKind, Event, LoadError};
use block2::{Block, RcBlock};
use futures_channel::mpsc;
use objc2::encode::{Encode, Encoding, RefEncode};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{self, NonNull};
use std::rc::{Rc, Weak};
use std::sync::OnceLock;

// ------------------------------------------------------------------------------------------------- C declarations

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

// SAFETY: the layouts above are CoreGraphics' (two doubles; a point and a size), with the names the runtime uses.
unsafe impl Encode for CGPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: as above.
unsafe impl Encode for CGSize {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: as above.
unsafe impl Encode for CGRect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[CGPoint::ENCODING, CGSize::ENCODING]);
}

/// `SecTrustRef`'s target, so that the runtime's type checks see `^{__SecTrust=}`.
#[repr(C)]
struct SecTrust {
    _p: [u8; 0],
}
// SAFETY: an opaque CoreFoundation type, only ever used behind a pointer.
unsafe impl RefEncode for SecTrust {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__SecTrust", &[]));
}

#[repr(C)]
struct DispatchQueue {
    _p: [u8; 0],
}

type TrustCallback = Block<dyn Fn(*mut SecTrust, u8, *mut c_void)>;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecTrustEvaluateAsyncWithError(
        trust: *mut SecTrust,
        queue: *const DispatchQueue,
        result: *const TrustCallback,
    ) -> i32;
    fn SecTrustGetCertificateCount(trust: *mut SecTrust) -> isize;
    fn SecTrustGetCertificateAtIndex(trust: *mut SecTrust, ix: isize) -> *const c_void;
    fn SecCertificateCopyData(cert: *const c_void) -> *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRetain(cf: *const c_void) -> *const c_void;
    fn CFRelease(cf: *const c_void);
    fn CFDataGetLength(data: *const c_void) -> isize;
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
}

unsafe extern "C" {
    static _dispatch_main_q: DispatchQueue;
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
}

const RTLD_LAZY: c_int = 0x1;

// WebKit and Foundation constants.
const POLICY_CANCEL: isize = 0;
const POLICY_ALLOW: isize = 1;
const CHALLENGE_USE: isize = 0;
const CHALLENGE_CANCEL: isize = 2;
const CHALLENGE_REJECT_SPACE: isize = 3;
const CREDENTIAL_NOT_KEPT: usize = 0;
const PERMISSION_DENY: isize = 2;
const NAVIGATION_LINK: isize = 0;
const UTF8: usize = 4;

// ------------------------------------------------------------------------------------------------------- helpers

/// Opens WebKit once (lazily: the first web tab, never at start).
fn webkit() -> bool {
    static OPEN: OnceLock<bool> = OnceLock::new();
    *OPEN.get_or_init(|| {
        // SAFETY: a constant, nul-terminated path to a system framework; dlopen of an already loaded image is a no-op.
        let h = unsafe {
            dlopen(
                c"/System/Library/Frameworks/WebKit.framework/WebKit".as_ptr(),
                RTLD_LAZY,
            )
        };
        !h.is_null() && AnyClass::get(c"WKWebView").is_some()
    })
}

fn wk(name: &CStr) -> Result<&'static AnyClass, String> {
    AnyClass::get(name).ok_or_else(|| format!("WebKit has no {}", name.to_string_lossy()))
}

fn ns_string(s: &str) -> Option<Retained<AnyObject>> {
    // SAFETY: NSString's initializer copies `len` bytes of UTF-8 from a live slice.
    unsafe {
        let a: Allocated<AnyObject> = msg_send![class!(NSString), alloc];
        msg_send![a, initWithBytes: s.as_ptr().cast::<c_void>(), length: s.len(), encoding: UTF8]
    }
}

/// An `NSString` (or nil) as Rust text.
///
/// # Safety
///
/// `obj` is nil or a live `NSString`.
unsafe fn string(obj: *mut AnyObject) -> String {
    if obj.is_null() {
        return String::new();
    }
    // SAFETY: `obj` is a live NSString (the caller's promise); UTF8String is valid while it lives.
    unsafe {
        let p: *const c_char = msg_send![obj, UTF8String];
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

/// `[url absoluteString]` of an `NSURL` (or nil).
///
/// # Safety
///
/// `url` is nil or a live `NSURL`.
unsafe fn url_text(url: *mut AnyObject) -> String {
    if url.is_null() {
        return String::new();
    }
    // SAFETY: as documented.
    unsafe { string(msg_send![url, absoluteString]) }
}

/// A message to an object whose class answers it only by forwarding (WebKit's `WKNSURLAuthenticationChallenge` wraps
/// the challenge that way), so `msg_send!`'s debug check, which looks the method up on the class, can't be used.
///
/// # Safety
///
/// `obj` is a live object that answers `sel` with no arguments and an object (or nil) result.
unsafe fn forwarded_obj(obj: *mut AnyObject, sel: Sel) -> *mut AnyObject {
    // SAFETY: objc_msgSend called through the signature of the method it reaches (the caller's promise).
    unsafe {
        let f: unsafe extern "C-unwind" fn(*mut AnyObject, Sel) -> *mut AnyObject =
            std::mem::transmute(objc2::ffi::objc_msgSend as unsafe extern "C-unwind" fn());
        f(obj, sel)
    }
}

/// As [`forwarded_obj`], for an `NSInteger` result.
///
/// # Safety
///
/// As [`forwarded_obj`], with an `NSInteger` result.
unsafe fn forwarded_int(obj: *mut AnyObject, sel: Sel) -> isize {
    // SAFETY: as above.
    unsafe {
        let f: unsafe extern "C-unwind" fn(*mut AnyObject, Sel) -> isize =
            std::mem::transmute(objc2::ffi::objc_msgSend as unsafe extern "C-unwind" fn());
        f(obj, sel)
    }
}

/// # Safety
///
/// `obj` is a live object.
unsafe fn responds(obj: *mut AnyObject, sel: Sel) -> bool {
    // SAFETY: every NSObject answers respondsToSelector:.
    unsafe { msg_send![obj, respondsToSelector: sel] }
}

/// `domain`, `code` and `localizedDescription` of an `NSError`.
///
/// # Safety
///
/// `err` is nil or a live `NSError` (a `CFErrorRef` is the same object).
unsafe fn load_error(err: *mut AnyObject) -> LoadError {
    if err.is_null() {
        return LoadError {
            domain: String::new(),
            code: 0,
            text: String::new(),
        };
    }
    // SAFETY: as documented.
    unsafe {
        let code: isize = msg_send![err, code];
        LoadError {
            domain: string(msg_send![err, domain]),
            code: code as i64,
            text: string(msg_send![err, localizedDescription]),
        }
    }
}

// ------------------------------------------------------------------------------------------------- shared state

/// A completion handler WebKit is waiting on.
enum Pending {
    Alert(RcBlock<dyn Fn()>),
    Confirm(RcBlock<dyn Fn(Bool)>),
    Prompt(RcBlock<dyn Fn(*mut AnyObject)>),
    Auth(RcBlock<dyn Fn(isize, *mut AnyObject)>),
    Files(RcBlock<dyn Fn(*mut AnyObject)>),
}

impl Pending {
    /// Answers "cancel".
    fn cancel(self) {
        match self {
            Pending::Alert(h) => h.call(()),
            Pending::Confirm(h) => h.call((Bool::NO,)),
            Pending::Prompt(h) | Pending::Files(h) => h.call((ptr::null_mut(),)),
            Pending::Auth(h) => h.call((CHALLENGE_CANCEL, ptr::null_mut())),
        }
    }
}

struct Shared {
    nav: RefCell<NavState>,
    pins: crate::PinFn,
    tx: RefCell<mpsc::Sender<Event>>,
    seq: Cell<u64>,
    pending: RefCell<HashMap<u64, Pending>>,
    /// The top-level address being loaded and whether it is a form post.
    loading: RefCell<Option<(String, bool)>>,
    /// The web view, for reading its committed address and title in callbacks (not retained: the page owns it).
    view: Cell<*mut AnyObject>,
    /// The address of the last top-level commit (`-[WKWebView URL]` also shows a provisional one: W6 wants this).
    committed: RefCell<Option<String>>,
}

impl Shared {
    fn emit(&self, ev: Event) -> bool {
        self.tx.borrow_mut().try_send(ev).is_ok()
    }

    /// Sends an event that waits for an answer; a full queue answers "cancel" at once.
    fn ask(&self, pending: Pending, ev: impl FnOnce(u64) -> Event) {
        let id = self.seq.get() + 1;
        self.seq.set(id);
        self.pending.borrow_mut().insert(id, pending);
        if !self.emit(ev(id))
            && let Some(p) = self.pending.borrow_mut().remove(&id)
        {
            p.cancel();
        }
    }

    fn take(&self, id: u64) -> Option<Pending> {
        self.pending.borrow_mut().remove(&id)
    }
}

const SHARED: &CStr = c"myxterm_shared";

/// The delegate's shared state, if the page still exists.
///
/// # Safety
///
/// `this` is a live delegate of the class made by [`delegate_class`].
unsafe fn shared(this: *mut AnyObject) -> Option<Rc<Shared>> {
    // SAFETY: `this` is our delegate (the caller's promise); its ivar holds null or a pointer from `Rc::into_raw`
    // whose count the page keeps until it clears the ivar.
    unsafe {
        let obj = &*this;
        let ivar = obj.class().instance_variable(SHARED)?;
        let p = *ivar.load::<*const c_void>(obj);
        if p.is_null() {
            return None;
        }
        let p = p.cast::<Shared>();
        Rc::increment_strong_count(p);
        Some(Rc::from_raw(p))
    }
}

// --------------------------------------------------------------------------------------------- delegate methods

extern "C" fn decide_action(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    action: *mut AnyObject,
    handler: *mut Block<dyn Fn(isize)>,
) {
    // SAFETY: WebKit passes a live navigation action and a decision handler of this type; `this` is our delegate.
    unsafe {
        let handler = &*handler;
        let Some(sh) = shared(this) else {
            return handler.call((POLICY_CANCEL,));
        };
        let request: *mut AnyObject = msg_send![action, request];
        let url = url_text(msg_send![request, URL]);
        let frame: *mut AnyObject = msg_send![action, targetFrame];
        let kind: isize = msg_send![action, navigationType];
        let target = if frame.is_null() {
            Target::NewWindow {
                user: kind == NAVIGATION_LINK,
            }
        } else {
            let main: bool = msg_send![frame, isMainFrame];
            if main { Target::Main } else { Target::Frame }
        };
        // A link with `download` (macOS 11.3+): not in this step (W11).
        if responds(action, sel!(shouldPerformDownload)) {
            let download: bool = msg_send![action, shouldPerformDownload];
            if download {
                handler.call((POLICY_CANCEL,));
                let name = url.rsplit('/').next().unwrap_or_default().to_string();
                sh.emit(Event::Download { name });
                return;
            }
        }
        let decision = policy::decide(&mut sh.nav.borrow_mut(), &url, target);
        match decision {
            Nav::Allow => {
                if target == Target::Main {
                    let method = string(msg_send![request, HTTPMethod]);
                    *sh.loading.borrow_mut() = Some((url, method.eq_ignore_ascii_case("POST")));
                }
                handler.call((POLICY_ALLOW,));
            }
            Nav::Cancel(stop) => {
                handler.call((POLICY_CANCEL,));
                // A frame's refused scheme is dropped quietly; the top level and pop-ups are reported.
                if target != Target::Frame {
                    sh.emit(Event::Stopped(stop));
                }
            }
        }
    }
}

extern "C" fn decide_response(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    response: *mut AnyObject,
    handler: *mut Block<dyn Fn(isize)>,
) {
    // SAFETY: WebKit passes a live navigation response and a decision handler of this type.
    unsafe {
        let handler = &*handler;
        let Some(sh) = shared(this) else {
            return handler.call((POLICY_CANCEL,));
        };
        let can_show: bool = msg_send![response, canShowMIMEType];
        let r: *mut AnyObject = msg_send![response, response];
        let mut attachment = false;
        if !r.is_null() {
            let http: bool = msg_send![r, isKindOfClass: class!(NSHTTPURLResponse)];
            if http && let Some(key) = ns_string("Content-Disposition") {
                let v = string(msg_send![r, valueForHTTPHeaderField: &*key]);
                attachment = v
                    .trim_start()
                    .to_ascii_lowercase()
                    .starts_with("attachment");
            }
        }
        if can_show && !attachment {
            return handler.call((POLICY_ALLOW,));
        }
        handler.call((POLICY_CANCEL,));
        let name = if r.is_null() {
            String::new()
        } else {
            string(msg_send![r, suggestedFilename])
        };
        sh.emit(Event::Download { name });
    }
}

extern "C" fn did_start(this: *mut AnyObject, _: Sel, _wv: *mut AnyObject, _nav: *mut AnyObject) {
    // SAFETY: `this` is our delegate.
    if let Some(sh) = unsafe { shared(this) } {
        sh.emit(Event::Started);
    }
}

extern "C" fn did_commit(this: *mut AnyObject, _: Sel, wv: *mut AnyObject, _nav: *mut AnyObject) {
    // SAFETY: `this` is our delegate and `wv` the live web view it serves.
    unsafe {
        let Some(sh) = shared(this) else { return };
        let url = url_text(msg_send![wv, URL]);
        sh.nav.borrow_mut().current = Origin::of(&url);
        *sh.committed.borrow_mut() = Some(url.clone());
        let posted = sh
            .loading
            .borrow()
            .as_ref()
            .is_some_and(|(u, p)| *p && *u == url);
        sh.emit(Event::Committed { url, posted });
    }
}

extern "C" fn did_finish(this: *mut AnyObject, _: Sel, wv: *mut AnyObject, _nav: *mut AnyObject) {
    // SAFETY: as above.
    unsafe {
        let Some(sh) = shared(this) else { return };
        let title = string(msg_send![wv, title]);
        sh.emit(Event::Finished { title });
    }
}

/// Key-value observation of the web view's `title`: the title arrives from the content process on its own, often
/// after the load finished.
extern "C" fn observe(
    this: *mut AnyObject,
    _: Sel,
    key: *mut AnyObject,
    object: *mut AnyObject,
    _change: *mut AnyObject,
    _context: *mut c_void,
) {
    // SAFETY: KVO passes the key path (an NSString) and the observed web view.
    unsafe {
        let Some(sh) = shared(this) else { return };
        if string(key) == "title" && !object.is_null() {
            let title = string(msg_send![object, title]);
            sh.emit(Event::Title { title });
        }
    }
}

extern "C" fn did_fail(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    _nav: *mut AnyObject,
    err: *mut AnyObject,
) {
    // SAFETY: WebKit passes a live NSError.
    unsafe {
        let Some(sh) = shared(this) else { return };
        sh.emit(Event::Failed(load_error(err)));
    }
}

extern "C" fn did_terminate(this: *mut AnyObject, _: Sel, _wv: *mut AnyObject) {
    // SAFETY: `this` is our delegate.
    if let Some(sh) = unsafe { shared(this) } {
        sh.emit(Event::Crashed);
    }
}

extern "C" fn challenge(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    ch: *mut AnyObject,
    handler: *mut Block<dyn Fn(isize, *mut AnyObject)>,
) {
    // SAFETY: WebKit passes a live NSURLAuthenticationChallenge and a completion handler of this type.
    unsafe {
        let handler = (*handler).copy();
        let Some(sh) = shared(this) else {
            return handler.call((CHALLENGE_CANCEL, ptr::null_mut()));
        };
        let space = forwarded_obj(ch, sel!(protectionSpace));
        let method = string(msg_send![space, authenticationMethod]);
        let raw_host = string(msg_send![space, host]);
        let port: isize = msg_send![space, port];
        let protocol = string(msg_send![space, protocol]);
        let https = protocol.eq_ignore_ascii_case("https");
        let port = u16::try_from(port).unwrap_or(if https { 443 } else { 80 });
        let host = Origin::of(&format!("https://{raw_host}:{port}/"))
            .map(|o| o.host)
            .unwrap_or(raw_host);
        match method.as_str() {
            "NSURLAuthenticationMethodServerTrust" => {
                let trust: *mut SecTrust = msg_send![space, serverTrust];
                if trust.is_null() {
                    return handler.call((CHALLENGE_CANCEL, ptr::null_mut()));
                }
                server_trust(&sh, trust, host, port, handler);
            }
            "NSURLAuthenticationMethodHTTPBasic"
            | "NSURLAuthenticationMethodHTTPDigest"
            | "NSURLAuthenticationMethodNTLM"
            | "NSURLAuthenticationMethodDefault" => {
                let realm = string(msg_send![space, realm]);
                let failures = forwarded_int(ch, sel!(previousFailureCount));
                sh.ask(Pending::Auth(handler), |id| Event::Auth {
                    id,
                    host,
                    port,
                    realm,
                    https,
                    retry: failures > 0,
                });
            }
            "NSURLAuthenticationMethodClientCertificate" => {
                handler.call((CHALLENGE_REJECT_SPACE, ptr::null_mut()));
                sh.emit(Event::Denied(Denied::ClientCertificate));
            }
            "NSURLAuthenticationMethodNegotiate" => {
                handler.call((CHALLENGE_REJECT_SPACE, ptr::null_mut()));
                sh.emit(Event::Denied(Denied::Negotiate));
            }
            _ => handler.call((CHALLENGE_CANCEL, ptr::null_mut())),
        }
    }
}

/// The server-trust challenge (W4): the system evaluates off the main thread and answers on it; a certificate it
/// doesn't trust meets the pin of this host:port.
///
/// # Safety
///
/// `trust` is the challenge's live `SecTrustRef`; called on the main thread.
unsafe fn server_trust(
    sh: &Rc<Shared>,
    trust: *mut SecTrust,
    host: String,
    port: u16,
    handler: RcBlock<dyn Fn(isize, *mut AnyObject)>,
) {
    let weak: Weak<Shared> = Rc::downgrade(sh);
    let main_host = sh
        .loading
        .borrow()
        .as_ref()
        .and_then(|(u, _)| Origin::of(u))
        .map(|o| o.host);
    let top = main_host.as_deref() == Some(host.as_str());
    let url = sh
        .loading
        .borrow()
        .as_ref()
        .map(|(u, _)| u.clone())
        .unwrap_or_default();
    let done = RcBlock::new(move |trust: *mut SecTrust, ok: u8, err: *mut c_void| {
        // SAFETY: the system calls this on the main queue with the trust it was given (retained below until here)
        // and a CFError that lives for this call.
        unsafe {
            let use_it = || {
                let cred: *mut AnyObject =
                    msg_send![class!(NSURLCredential), credentialForTrust: trust];
                handler.call((CHALLENGE_USE, cred));
            };
            let Some(sh) = weak.upgrade() else {
                handler.call((CHALLENGE_CANCEL, ptr::null_mut()));
                CFRelease(trust as *const c_void);
                return;
            };
            if ok != 0 {
                use_it();
                CFRelease(trust as *const c_void);
                return;
            }
            let der = leaf(trust);
            let verdict = match &der {
                Some(d) => policy::trust((sh.pins)(&host, port), &policy::sha256(d)),
                None => Trust::Changed,
            };
            if verdict == Trust::Accept {
                use_it();
            } else {
                handler.call((CHALLENGE_CANCEL, ptr::null_mut()));
                if top {
                    sh.emit(Event::Certificate {
                        host: host.clone(),
                        port,
                        url: url.clone(),
                        der: der.unwrap_or_default(),
                        trust: verdict,
                        reason: load_error(err.cast()).text,
                    });
                } else {
                    sh.emit(Event::SubresourceCertificate { host: host.clone() });
                }
            }
            CFRelease(trust as *const c_void);
        }
    });
    // SAFETY: the trust is retained for the callback, which releases it; the block is copied by the call.
    unsafe {
        CFRetain(trust as *const c_void);
        let status = SecTrustEvaluateAsyncWithError(trust, &raw const _dispatch_main_q, &*done);
        if status != 0 {
            CFRelease(trust as *const c_void);
            // Not evaluated: nothing is trusted.
            done.call((ptr::null_mut(), 0, ptr::null_mut()));
        }
    }
}

/// The leaf certificate's DER.
///
/// # Safety
///
/// `trust` is a live `SecTrustRef`.
unsafe fn leaf(trust: *mut SecTrust) -> Option<Vec<u8>> {
    // SAFETY: as documented; the copied data is released here.
    unsafe {
        if trust.is_null() || SecTrustGetCertificateCount(trust) < 1 {
            return None;
        }
        let cert = SecTrustGetCertificateAtIndex(trust, 0);
        if cert.is_null() {
            return None;
        }
        let data = SecCertificateCopyData(cert);
        if data.is_null() {
            return None;
        }
        let len = usize::try_from(CFDataGetLength(data)).unwrap_or(0);
        let p = CFDataGetBytePtr(data);
        let out = if p.is_null() {
            Vec::new()
        } else {
            std::slice::from_raw_parts(p, len).to_vec()
        };
        CFRelease(data);
        Some(out)
    }
}

extern "C" fn create_window(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    _config: *mut AnyObject,
    action: *mut AnyObject,
    _features: *mut AnyObject,
) -> *mut AnyObject {
    // SAFETY: WebKit passes a live navigation action. Returning nil opens nothing.
    unsafe {
        if let Some(sh) = shared(this) {
            let request: *mut AnyObject = msg_send![action, request];
            let url = url_text(msg_send![request, URL]);
            let kind: isize = msg_send![action, navigationType];
            let target = Target::NewWindow {
                user: kind == NAVIGATION_LINK,
            };
            if let Nav::Cancel(stop @ Stop::NewWindow { .. }) =
                policy::decide(&mut sh.nav.borrow_mut(), &url, target)
            {
                sh.emit(Event::Stopped(stop));
            }
        }
    }
    ptr::null_mut()
}

extern "C" fn js_alert(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    message: *mut AnyObject,
    _frame: *mut AnyObject,
    handler: *mut Block<dyn Fn()>,
) {
    // SAFETY: WebKit passes a live NSString and a handler of this type.
    unsafe {
        let handler = (*handler).copy();
        let Some(sh) = shared(this) else {
            return handler.call(());
        };
        let text = string(message);
        sh.ask(Pending::Alert(handler), |id| Event::Dialog {
            id,
            kind: DialogKind::Alert,
            text,
        });
    }
}

extern "C" fn js_confirm(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    message: *mut AnyObject,
    _frame: *mut AnyObject,
    handler: *mut Block<dyn Fn(Bool)>,
) {
    // SAFETY: as above.
    unsafe {
        let handler = (*handler).copy();
        let Some(sh) = shared(this) else {
            return handler.call((Bool::NO,));
        };
        let text = string(message);
        sh.ask(Pending::Confirm(handler), |id| Event::Dialog {
            id,
            kind: DialogKind::Confirm,
            text,
        });
    }
}

extern "C" fn js_prompt(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    prompt: *mut AnyObject,
    default: *mut AnyObject,
    _frame: *mut AnyObject,
    handler: *mut Block<dyn Fn(*mut AnyObject)>,
) {
    // SAFETY: as above.
    unsafe {
        let handler = (*handler).copy();
        let Some(sh) = shared(this) else {
            return handler.call((ptr::null_mut(),));
        };
        let text = string(prompt);
        let default = string(default);
        sh.ask(Pending::Prompt(handler), |id| Event::Dialog {
            id,
            kind: DialogKind::Prompt { default },
            text,
        });
    }
}

extern "C" fn open_panel(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    params: *mut AnyObject,
    _frame: *mut AnyObject,
    handler: *mut Block<dyn Fn(*mut AnyObject)>,
) {
    // SAFETY: WebKit passes live open-panel parameters and a handler of this type.
    unsafe {
        let handler = (*handler).copy();
        let Some(sh) = shared(this) else {
            return handler.call((ptr::null_mut(),));
        };
        let multiple: bool = msg_send![params, allowsMultipleSelection];
        sh.ask(Pending::Files(handler), |id| Event::Files { id, multiple });
    }
}

extern "C" fn media_permission(
    this: *mut AnyObject,
    _: Sel,
    _wv: *mut AnyObject,
    _origin: *mut AnyObject,
    _frame: *mut AnyObject,
    kind: isize,
    handler: *mut Block<dyn Fn(isize)>,
) {
    // SAFETY: WebKit passes a decision handler of this type.
    unsafe {
        (*handler).call((PERMISSION_DENY,));
        if let Some(sh) = shared(this) {
            sh.emit(Event::Denied(if kind == 1 {
                Denied::Microphone
            } else {
                Denied::Camera
            }));
        }
    }
}

/// The context menu keeps copy, paste and following a link in this tab; everything that would leave the tab or start
/// another program goes (open in a new window, download, search the web, look up, share, services, inspect, reload,
/// back and forward: our toolbar has those).
extern "C" fn will_open_menu(
    this: *mut AnyObject,
    _: Sel,
    menu: *mut AnyObject,
    event: *mut AnyObject,
) {
    const KEEP_IDS: &[&str] = &[
        "WKMenuItemIdentifierCopy",
        "WKMenuItemIdentifierCopyImage",
        "WKMenuItemIdentifierCopyLink",
        "WKMenuItemIdentifierCopyMediaLink",
        "WKMenuItemIdentifierPaste",
        "WKMenuItemIdentifierOpenLink",
    ];
    const KEEP_ACTIONS: &[&str] = &[
        "cut:",
        "copy:",
        "paste:",
        "pasteAsPlainText:",
        "selectAll:",
        "undo:",
        "redo:",
        "delete:",
    ];
    // SAFETY: AppKit passes the live menu about to open; `this` is our WKWebView subclass, whose superclass
    // implements this method.
    unsafe {
        let obj = &*this;
        if let Some(sup) = obj.class().superclass() {
            let _: () = msg_send![super(obj, sup), willOpenMenu: menu, withEvent: event];
        }
        if menu.is_null() {
            return;
        }
        let items: *mut AnyObject = msg_send![menu, itemArray];
        let n: usize = msg_send![items, count];
        for i in 0..n {
            let item: *mut AnyObject = msg_send![items, objectAtIndex: i];
            let sep: bool = msg_send![item, isSeparatorItem];
            if sep {
                continue;
            }
            let id = string(msg_send![item, identifier]);
            let action: Option<Sel> = msg_send![item, action];
            let has_sub: bool = msg_send![item, hasSubmenu];
            let keep = !has_sub
                && (KEEP_IDS.contains(&id.as_str())
                    || action.is_some_and(|a| {
                        a.name().to_str().is_ok_and(|n| KEEP_ACTIONS.contains(&n))
                    }));
            if !keep {
                let _: () = msg_send![menu, removeItem: item];
            }
        }
        // No separator first, last or twice.
        let items: *mut AnyObject = msg_send![menu, itemArray];
        let n: usize = msg_send![items, count];
        let mut last_sep = true;
        let mut drop = Vec::new();
        for i in 0..n {
            let item: *mut AnyObject = msg_send![items, objectAtIndex: i];
            let sep: bool = msg_send![item, isSeparatorItem];
            if sep && last_sep {
                drop.push(item);
            }
            last_sep = sep;
        }
        if n > 0 {
            let item: *mut AnyObject = msg_send![items, objectAtIndex: n - 1];
            let sep: bool = msg_send![item, isSeparatorItem];
            if sep && !drop.contains(&item) {
                drop.push(item);
            }
        }
        for item in drop {
            let _: () = msg_send![menu, removeItem: item];
        }
    }
}

// --------------------------------------------------------------------------------------------------- classes

fn delegate_class() -> &'static AnyClass {
    static CLASS: OnceLock<&'static AnyClass> = OnceLock::new();
    CLASS.get_or_init(|| {
        let mut b = ClassBuilder::new(c"MyXtermWebDelegate", class!(NSObject))
            .expect("the class is only registered here");
        b.add_ivar::<*const c_void>(SHARED);
        // SAFETY: each function's signature matches the WebKit delegate method of its selector (objects and blocks as
        // pointers, NSInteger as isize, BOOL as bool/Bool).
        unsafe {
            b.add_method(
                sel!(webView:decidePolicyForNavigationAction:decisionHandler:),
                decide_action as extern "C" fn(_, _, _, _, _),
            );
            b.add_method(
                sel!(webView:decidePolicyForNavigationResponse:decisionHandler:),
                decide_response as extern "C" fn(_, _, _, _, _),
            );
            b.add_method(
                sel!(webView:didStartProvisionalNavigation:),
                did_start as extern "C" fn(_, _, _, _),
            );
            b.add_method(sel!(webView:didCommitNavigation:), did_commit as extern "C" fn(_, _, _, _));
            b.add_method(sel!(webView:didFinishNavigation:), did_finish as extern "C" fn(_, _, _, _));
            b.add_method(
                sel!(webView:didFailProvisionalNavigation:withError:),
                did_fail as extern "C" fn(_, _, _, _, _),
            );
            b.add_method(
                sel!(webView:didFailNavigation:withError:),
                did_fail as extern "C" fn(_, _, _, _, _),
            );
            b.add_method(
                sel!(webView:didReceiveAuthenticationChallenge:completionHandler:),
                challenge as extern "C" fn(_, _, _, _, _),
            );
            b.add_method(
                sel!(observeValueForKeyPath:ofObject:change:context:),
                observe as extern "C" fn(_, _, _, _, _, _),
            );
            b.add_method(
                sel!(webViewWebContentProcessDidTerminate:),
                did_terminate as extern "C" fn(_, _, _),
            );
            b.add_method(
                sel!(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:),
                create_window as extern "C" fn(_, _, _, _, _, _) -> _,
            );
            b.add_method(
                sel!(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:),
                js_alert as extern "C" fn(_, _, _, _, _, _),
            );
            b.add_method(
                sel!(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:),
                js_confirm as extern "C" fn(_, _, _, _, _, _),
            );
            b.add_method(
                sel!(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:),
                js_prompt as extern "C" fn(_, _, _, _, _, _, _),
            );
            b.add_method(
                sel!(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:),
                open_panel as extern "C" fn(_, _, _, _, _, _),
            );
            b.add_method(
                sel!(webView:requestMediaCapturePermissionForOrigin:initiatedByFrame:type:decisionHandler:),
                media_permission as extern "C" fn(_, _, _, _, _, _, _),
            );
        }
        b.register()
    })
}

fn view_class() -> Result<&'static AnyClass, String> {
    static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
    CLASS
        .get_or_init(|| {
            let sup = AnyClass::get(c"WKWebView")?;
            let mut b = ClassBuilder::new(c"MyXtermWKWebView", sup)?;
            // SAFETY: the signature matches -[NSView willOpenMenu:withEvent:].
            unsafe {
                b.add_method(
                    sel!(willOpenMenu:withEvent:),
                    will_open_menu as extern "C" fn(_, _, _, _),
                );
            }
            Some(b.register())
        })
        .ok_or_else(|| "WKWebView can't be subclassed".to_string())
}

// ------------------------------------------------------------------------------------------------------ the page

pub(crate) struct Page {
    view: Retained<AnyObject>,
    delegate: Retained<AnyObject>,
    shared: Rc<Shared>,
    attached: Cell<bool>,
}

impl Page {
    pub(crate) fn new(config: Config, tx: mpsc::Sender<Event>) -> Result<Page, String> {
        // SAFETY: NSThread answers isMainThread from any thread.
        let main: bool = unsafe { msg_send![class!(NSThread), isMainThread] };
        if !main {
            return Err("a web page can only be made on the main thread".into());
        }
        if !webkit() {
            return Err("WebKit couldn't be loaded".into());
        }
        let shared = Rc::new(Shared {
            nav: RefCell::new(NavState::new(config.home)),
            pins: config.pins,
            tx: RefCell::new(tx),
            seq: Cell::new(0),
            pending: RefCell::new(HashMap::new()),
            loading: RefCell::new(None),
            view: Cell::new(ptr::null_mut()),
            committed: RefCell::new(None),
        });
        let cfg_class = wk(c"WKWebViewConfiguration")?;
        let store_class = wk(c"WKWebsiteDataStore")?;
        let view_class = view_class()?;
        // SAFETY: on the main thread (checked above), with WebKit loaded; every selector is public WebKit/AppKit API
        // of the class it is sent to, guarded by respondsToSelector: where it is newer than macOS 11.
        unsafe {
            let config: Retained<AnyObject> = msg_send![cfg_class, new];
            // W8: nothing of this page reaches the disk, and no two pages share cookies.
            let store: Retained<AnyObject> = msg_send![store_class, nonPersistentDataStore];
            let _: () = msg_send![&*config, setWebsiteDataStore: &*store];
            let prefs: *mut AnyObject = msg_send![&*config, preferences];
            let _: () = msg_send![prefs, setJavaScriptCanOpenWindowsAutomatically: false];
            // W10: the fraudulent-site check would send (hashed) addresses of internal devices out: off.
            if responds(prefs, sel!(setFraudulentWebsiteWarningEnabled:)) {
                let _: () = msg_send![prefs, setFraudulentWebsiteWarningEnabled: false];
            }
            let rect = CGRect {
                origin: CGPoint { x: 0.0, y: 0.0 },
                size: CGSize {
                    width: 0.0,
                    height: 0.0,
                },
            };
            let a: Allocated<AnyObject> = msg_send![view_class, alloc];
            let view: Option<Retained<AnyObject>> =
                msg_send![a, initWithFrame: rect, configuration: &*config];
            let view = view.ok_or("WKWebView couldn't be made")?;
            let vp = Retained::as_ptr(&view).cast_mut();
            // W13: no back/forward by trackpad swipe; zoom is ours, not pinch.
            let _: () = msg_send![vp, setAllowsBackForwardNavigationGestures: false];
            let _: () = msg_send![vp, setAllowsMagnification: false];
            // W2: the inspector stays closed (macOS 13.3+; it is off by default before).
            if responds(vp, sel!(setInspectable:)) {
                let _: () = msg_send![vp, setInspectable: false];
            }
            let a: Allocated<AnyObject> = msg_send![delegate_class(), alloc];
            let delegate: Retained<AnyObject> = msg_send![a, init];
            let dp = Retained::as_ptr(&delegate).cast_mut();
            if let Some(ivar) = delegate_class().instance_variable(SHARED) {
                ivar.load_ptr::<*const c_void>(&*dp)
                    .write(Rc::into_raw(shared.clone()).cast());
            }
            let _: () = msg_send![vp, setNavigationDelegate: dp];
            let _: () = msg_send![vp, setUIDelegate: dp];
            if let Some(key) = ns_string("title") {
                let _: () = msg_send![
                    vp,
                    addObserver: dp,
                    forKeyPath: &*key,
                    options: 1usize,
                    context: ptr::null_mut::<c_void>()
                ];
            }
            shared.view.set(vp);
            Ok(Page {
                view,
                delegate,
                shared,
                attached: Cell::new(false),
            })
        }
    }

    fn vp(&self) -> *mut AnyObject {
        Retained::as_ptr(&self.view).cast_mut()
    }

    pub(crate) fn attach(
        &self,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> Result<gpui::NativeView, String> {
        if self.attached.replace(true) {
            return Err("the page is already shown".into());
        }
        // SAFETY: a live WKWebView made by this page and never put in a view hierarchy; GPUI retains it and owns its
        // frame, visibility and order from now on (we never touch those).
        unsafe { gpui::NativeView::new(NonNull::from(&*self.view).cast(), window, cx) }
            .map_err(|e| e.to_string())
    }

    pub(crate) fn load(&self, url: &str) {
        self.shared.nav.borrow_mut().once = Some(url.to_string());
        // SAFETY: main thread; public Foundation/WebKit API on live objects.
        unsafe {
            let Some(s) = ns_string(url) else { return };
            let u: *mut AnyObject = msg_send![class!(NSURL), URLWithString: &*s];
            if u.is_null() {
                return;
            }
            let req: *mut AnyObject = msg_send![class!(NSURLRequest), requestWithURL: u];
            let _: *mut AnyObject = msg_send![self.vp(), loadRequest: req];
        }
    }

    pub(crate) fn allow_host(&self, host: &str) {
        let mut nav = self.shared.nav.borrow_mut();
        if !nav.allowed.iter().any(|h| h == host) {
            nav.allowed.push(host.to_string());
        }
    }

    pub(crate) fn back(&self) {
        // SAFETY: main thread; public WebKit API.
        unsafe {
            let _: *mut AnyObject = msg_send![self.vp(), goBack];
        }
    }

    pub(crate) fn forward(&self) {
        // SAFETY: as above.
        unsafe {
            let _: *mut AnyObject = msg_send![self.vp(), goForward];
        }
    }

    pub(crate) fn reload(&self) {
        // SAFETY: as above.
        unsafe {
            let _: *mut AnyObject = msg_send![self.vp(), reload];
        }
    }

    pub(crate) fn stop(&self) {
        // SAFETY: as above.
        unsafe {
            let _: () = msg_send![self.vp(), stopLoading];
        }
    }

    pub(crate) fn can_go_back(&self) -> bool {
        // SAFETY: as above.
        unsafe { msg_send![self.vp(), canGoBack] }
    }

    pub(crate) fn can_go_forward(&self) -> bool {
        // SAFETY: as above.
        unsafe { msg_send![self.vp(), canGoForward] }
    }

    pub(crate) fn committed_url(&self) -> Option<String> {
        self.shared.committed.borrow().clone()
    }

    pub(crate) fn answer_dialog(&self, id: u64, answer: DialogAnswer) {
        let Some(p) = self.shared.take(id) else {
            return;
        };
        match (p, answer) {
            (Pending::Alert(h), _) => h.call(()),
            (Pending::Confirm(h), a) => h.call((Bool::new(matches!(a, DialogAnswer::Ok(_))),)),
            (Pending::Prompt(h), DialogAnswer::Ok(text)) => match ns_string(&text) {
                Some(s) => h.call((Retained::as_ptr(&s).cast_mut(),)),
                None => h.call((ptr::null_mut(),)),
            },
            (other, _) => other.cancel(),
        }
    }

    pub(crate) fn answer_auth(&self, id: u64, answer: Option<(&str, &str)>) {
        let Some(p) = self.shared.take(id) else {
            return;
        };
        let Pending::Auth(h) = p else {
            return p.cancel();
        };
        let Some((user, password)) = answer else {
            return h.call((CHALLENGE_CANCEL, ptr::null_mut()));
        };
        let (Some(u), Some(pw)) = (ns_string(user), ns_string(password)) else {
            return h.call((CHALLENGE_CANCEL, ptr::null_mut()));
        };
        // SAFETY: public Foundation API; persistence "none": the engine never keeps the password (W7).
        unsafe {
            let cred: *mut AnyObject = msg_send![
                class!(NSURLCredential),
                credentialWithUser: &*u,
                password: &*pw,
                persistence: CREDENTIAL_NOT_KEPT
            ];
            h.call((CHALLENGE_USE, cred));
        }
    }

    pub(crate) fn answer_files(&self, id: u64, files: Vec<std::path::PathBuf>) {
        let Some(p) = self.shared.take(id) else {
            return;
        };
        let Pending::Files(h) = p else {
            return p.cancel();
        };
        if files.is_empty() {
            return h.call((ptr::null_mut(),));
        }
        // SAFETY: public Foundation API; the URLs live in the array, which lives until the handler returns.
        unsafe {
            let urls: Vec<Retained<AnyObject>> = files
                .iter()
                .filter_map(|f| f.to_str())
                .filter_map(ns_string)
                .filter_map(|s| {
                    let u: Option<Retained<AnyObject>> =
                        msg_send![class!(NSURL), fileURLWithPath: &*s];
                    u
                })
                .collect();
            let ptrs: Vec<*mut AnyObject> = urls
                .iter()
                .map(|u| Retained::as_ptr(u).cast_mut())
                .collect();
            let array: *mut AnyObject = msg_send![
                class!(NSArray),
                arrayWithObjects: ptrs.as_ptr(),
                count: ptrs.len()
            ];
            h.call((array,));
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        // SAFETY: main thread (the page is not Send); public WebKit API. The delegate is detached before its state
        // goes, so no callback can reach freed memory; every waiting handler is answered "cancel".
        unsafe {
            let vp = self.vp();
            let _: () = msg_send![vp, stopLoading];
            let nil: *mut AnyObject = ptr::null_mut();
            let _: () = msg_send![vp, setNavigationDelegate: nil];
            let _: () = msg_send![vp, setUIDelegate: nil];
            let dp = Retained::as_ptr(&self.delegate).cast_mut();
            if let Some(key) = ns_string("title") {
                let _: () = msg_send![vp, removeObserver: dp, forKeyPath: &*key];
            }
            self.shared.view.set(ptr::null_mut());
            let pending: Vec<Pending> = self
                .shared
                .pending
                .borrow_mut()
                .drain()
                .map(|(_, p)| p)
                .collect();
            for p in pending {
                p.cancel();
            }
            if let Some(ivar) = delegate_class().instance_variable(SHARED) {
                let slot = ivar.load_ptr::<*const c_void>(&*dp);
                let p = slot.read();
                slot.write(ptr::null());
                if !p.is_null() {
                    drop(Rc::from_raw(p.cast::<Shared>()));
                }
            }
        }
    }
}
