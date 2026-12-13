//! Calls into the core through Tauri's `invoke`. A call has a deadline, its answer is read into the type of
//! `vitals-ipc`, and every failure is one `IpcError` the screens show by kind.

use serde::Serialize;
use serde::de::DeserializeOwned;
use vitals_ipc::{CommandErrorBody, CommandErrorKind};

use crate::i18n::Locale;

/// A command that has not answered by then is reported, not waited for.
const DEADLINE_MS: u32 = 15_000;

/// A command that waits for the UAC prompt and then for Windows (a restore point can take a minute): only a hung
/// core is reported
pub const UAC_DEADLINE_MS: u32 = 600_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcErrorKind {
    /// The core could not read its database
    Storage,
    /// The core refused the arguments, or the answer did not read as its type
    Invalid,
    Io,
    Timeout,
    /// Not in the Vitals window: a plain browser has no core to call
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpcError {
    pub kind: IpcErrorKind,
    pub message: String,
}

impl IpcError {
    fn new(kind: IpcErrorKind, message: String) -> Self {
        Self { kind, message }
    }

    /// The error a command reported, as one part of an answer carries it.
    pub fn from_body(body: &CommandErrorBody) -> Self {
        Self::new(
            match body.kind {
                CommandErrorKind::Storage => IpcErrorKind::Storage,
                CommandErrorKind::Invalid => IpcErrorKind::Invalid,
                CommandErrorKind::Io => IpcErrorKind::Io,
            },
            body.message.clone(),
        )
    }

    /// What happened and what to do, by the kind of the failure.
    pub fn text(&self, locale: Locale) -> &'static str {
        let texts = &locale.texts().common;
        match self.kind {
            IpcErrorKind::Storage => texts.storage,
            IpcErrorKind::Timeout => texts.timeout,
            IpcErrorKind::Unavailable => texts.unavailable,
            IpcErrorKind::Invalid | IpcErrorKind::Io => texts.unexpected,
        }
    }
}

/// The error a command reported, or the core not answering at all.
fn from_rejection(command: &str, rejection: Result<CommandErrorBody, String>) -> IpcError {
    match rejection {
        Ok(body) => IpcError {
            message: format!("{command}: {}", body.message),
            ..IpcError::from_body(&body)
        },
        Err(raw) => IpcError::new(IpcErrorKind::Unavailable, format!("{command}: {raw}")),
    }
}

#[cfg(target_arch = "wasm32")]
mod bridge {
    use wasm_bindgen::prelude::*;

    // `withGlobalTauri` puts the API on the window; outside Tauri (a plain browser) there is none, and the call
    // rejects instead of throwing, so it becomes `Unavailable` like any other refusal. The window controls and the
    // event listener resolve to nothing there
    #[wasm_bindgen(inline_js = "export function invoke(command, args) {
        const core = window.__TAURI__ && window.__TAURI__.core;
        return core ? core.invoke(command, args) : Promise.reject('not in the Vitals window');
    }
    export function control(action) {
        const api = window.__TAURI__ && window.__TAURI__.window;
        return api ? api.getCurrentWindow()[action]() : Promise.resolve();
    }
    export function maximized() {
        const api = window.__TAURI__ && window.__TAURI__.window;
        return api ? api.getCurrentWindow().isMaximized() : Promise.resolve(false);
    }
    export function listen(name, handler) {
        const api = window.__TAURI__ && window.__TAURI__.event;
        return api ? api.listen(name, (event) => handler(event.payload)) : Promise.resolve();
    }")]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub async fn invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch)]
        pub async fn control(action: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch)]
        pub async fn maximized() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch)]
        pub async fn listen(
            name: &str,
            handler: &Closure<dyn Fn(JsValue)>,
        ) -> Result<JsValue, JsValue>;
    }
}

/// Calls a command of the core and reads its answer as `T`.
///
/// # Errors
///
/// The kind the command reported, a timeout, an answer of another shape, or no core outside the Vitals window.
pub async fn call<T: DeserializeOwned, A: Serialize>(
    command: &'static str,
    args: &A,
) -> Result<T, IpcError> {
    call_within(command, args, DEADLINE_MS).await
}

/// `call` with a deadline of its own.
///
/// # Errors
///
/// As `call`.
#[cfg(target_arch = "wasm32")]
pub async fn call_within<T: DeserializeOwned, A: Serialize>(
    command: &'static str,
    args: &A,
    deadline_ms: u32,
) -> Result<T, IpcError> {
    use futures::future::{Either, select};

    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    let args = args
        .serialize(&serializer)
        .map_err(|error| IpcError::new(IpcErrorKind::Invalid, format!("{command}: {error}")))?;
    let call = Box::pin(bridge::invoke(command, args));
    let deadline = gloo_timers::future::TimeoutFuture::new(deadline_ms);
    let answer = match select(call, deadline).await {
        Either::Left((answer, _)) => answer,
        Either::Right(((), _)) => {
            return Err(IpcError::new(
                IpcErrorKind::Timeout,
                format!("{command}: no answer in {deadline_ms} ms"),
            ));
        }
    };
    match answer {
        Ok(value) => serde_wasm_bindgen::from_value(value)
            .map_err(|error| IpcError::new(IpcErrorKind::Invalid, format!("{command}: {error}"))),
        Err(rejection) => {
            let body = serde_wasm_bindgen::from_value::<CommandErrorBody>(rejection.clone())
                .map_err(|_| format!("{rejection:?}"));
            Err(from_rejection(command, body))
        }
    }
}

/// Native builds (the tests) have no core to call.
///
/// # Errors
///
/// Always `Unavailable`.
#[cfg(not(target_arch = "wasm32"))]
#[allow(
    clippy::unused_async,
    reason = "the same signature as the window build"
)]
pub async fn call_within<T: DeserializeOwned, A: Serialize>(
    command: &'static str,
    _args: &A,
    _deadline_ms: u32,
) -> Result<T, IpcError> {
    Err(from_rejection(
        command,
        Err("not in the Vitals window".to_owned()),
    ))
}

/// What the title bar asks of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControl {
    Minimize,
    ToggleMaximize,
    Close,
}

impl WindowControl {
    /// The method of Tauri's window object.
    const fn method(self) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::ToggleMaximize => "toggleMaximize",
            Self::Close => "close",
        }
    }
}

/// Asks the window to minimize, toggle its maximized state or close. Outside the Vitals window it does nothing.
#[cfg(target_arch = "wasm32")]
pub fn control_window(control: WindowControl) {
    wasm_bindgen_futures::spawn_local(async move {
        // A refused control has nothing to show: the window stays as it is
        let _ = bridge::control(control.method()).await;
    });
}

/// Native builds (the tests) have no window to control.
#[cfg(not(target_arch = "wasm32"))]
pub fn control_window(control: WindowControl) {
    let _ = control.method();
}

/// Whether the window is maximized; `false` outside the Vitals window.
#[cfg(target_arch = "wasm32")]
pub async fn is_maximized() -> bool {
    bridge::maximized()
        .await
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// Native builds (the tests) have no window.
#[cfg(not(target_arch = "wasm32"))]
#[allow(
    clippy::unused_async,
    reason = "the same signature as the window build"
)]
pub async fn is_maximized() -> bool {
    false
}

/// Calls `handler` with the payload of every `navigate` event of the core, for as long as the window lives. Outside
/// the Vitals window nothing is registered.
#[cfg(target_arch = "wasm32")]
pub fn on_navigate(handler: impl Fn(String) + 'static) {
    use wasm_bindgen::prelude::Closure;

    let callback =
        Closure::<dyn Fn(wasm_bindgen::JsValue)>::new(move |payload: wasm_bindgen::JsValue| {
            if let Some(text) = payload.as_string() {
                handler(text);
            }
        });
    wasm_bindgen_futures::spawn_local(async move {
        let _ = bridge::listen(vitals_ipc::event::NAVIGATE, &callback).await;
        // The listener lives as long as the window does
        callback.forget();
    });
}

/// Native builds (the tests) receive no events.
#[cfg(not(target_arch = "wasm32"))]
pub fn on_navigate(_handler: impl Fn(String) + 'static) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reported_error_keeps_its_kind() {
        let error = from_rejection(
            "health_overview",
            Ok(CommandErrorBody {
                kind: CommandErrorKind::Storage,
                message: "locked".to_owned(),
            }),
        );
        assert_eq!(error.kind, IpcErrorKind::Storage);
        assert_eq!(error.text(Locale::En), Locale::En.texts().common.storage);
    }

    #[test]
    fn a_window_control_names_its_tauri_method() {
        assert_eq!(WindowControl::Minimize.method(), "minimize");
        assert_eq!(WindowControl::ToggleMaximize.method(), "toggleMaximize");
        assert_eq!(WindowControl::Close.method(), "close");
    }

    #[test]
    fn outside_the_window_the_controls_do_nothing() {
        use futures::FutureExt;

        control_window(WindowControl::Close);
        on_navigate(|_| unreachable!("no event outside the window"));
        assert_eq!(is_maximized().now_or_never(), Some(false));
    }

    #[test]
    fn no_core_means_unavailable() {
        let error = from_rejection("minidumps", Err("undefined".to_owned()));
        assert_eq!(error.kind, IpcErrorKind::Unavailable);
    }
}
