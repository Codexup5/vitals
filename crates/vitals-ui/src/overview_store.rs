//! The one overview answer the frame and the overview page share, through the Leptos context. The frame asks once at
//! start, the page when it opens and on a refresh; one call runs at a time, and an ask while it runs joins it.
//! Nothing polls.

use leptos::prelude::*;
use leptos::task::spawn_local;
use vitals_ipc::{Overview, command};

use crate::i18n::Locale;
use crate::ipc::{self, IpcError};

/// The last answer, the error of the last call and whether a call runs
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverviewState {
    pub answer: Option<Overview>,
    pub error: Option<IpcError>,
    pub is_reading: bool,
}

impl OverviewState {
    /// Marks a call as running; `false` while one already runs, and the state stays as it was
    pub fn start(&mut self) -> bool {
        if self.is_reading {
            return false;
        }
        self.is_reading = true;
        true
    }

    /// Takes the answer of the running call: a failure keeps the last answer
    pub fn finish(&mut self, answer: Result<Overview, IpcError>) {
        self.is_reading = false;
        match answer {
            Ok(overview) => {
                self.answer = Some(overview);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// What the page shows: the last answer, or else the words of the failure; `None` before the first of either
    pub fn shown(&self, locale: Locale) -> Option<Result<&Overview, &'static str>> {
        self.answer
            .as_ref()
            .map(Ok)
            .or_else(|| self.error.as_ref().map(|error| Err(error.text(locale))))
    }

    /// The words of a failed call whose last answer still stands
    pub fn stale_error(&self, locale: Locale) -> Option<&'static str> {
        self.answer
            .as_ref()
            .and(self.error.as_ref())
            .map(|error| error.text(locale))
    }
}

/// The overview state of the window, shared through the Leptos context.
#[derive(Debug, Clone, Copy)]
pub struct OverviewStore(RwSignal<OverviewState>);

impl OverviewStore {
    pub fn provide() -> Self {
        let store = Self(RwSignal::new(OverviewState::default()));
        provide_context(store);
        store
    }

    pub fn get() -> Self {
        use_context::<Self>().unwrap_or_else(Self::provide)
    }

    /// Reads the state, tracking it
    pub fn with<T>(self, read: impl FnOnce(&OverviewState) -> T) -> T {
        self.0.with(read)
    }

    /// Asks the core for the overview, unless a call already runs
    pub fn ask(self) {
        let started = self.0.try_maybe_update(|state| {
            let started = state.start();
            (started, started)
        });
        if started != Some(true) {
            return;
        }
        spawn_local(async move {
            let answer = ipc::call(command::OVERVIEW, &()).await;
            self.0.try_update(|state| state.finish(answer));
        });
    }
}

#[cfg(test)]
mod tests {
    use vitals_ipc::{CommandErrorBody, CommandErrorKind, Part};

    use super::*;
    use crate::ipc::IpcErrorKind;

    const EN: Locale = Locale::En;

    fn part<T>() -> Part<T> {
        Err(CommandErrorBody {
            kind: CommandErrorKind::Io,
            message: String::new(),
        })
    }

    fn answer(checked_at: i64) -> Overview {
        Overview {
            errors: part(),
            disks: part(),
            runners: None,
            sensors: part(),
            startup: part(),
            updates: part(),
            network: part(),
            optimize: part(),
            attention: Vec::new(),
            checked_at,
            uptime_seconds: 0,
        }
    }

    fn timeout() -> IpcError {
        IpcError {
            kind: IpcErrorKind::Timeout,
            message: String::new(),
        }
    }

    fn after(answers: Vec<Result<Overview, IpcError>>) -> OverviewState {
        let mut state = OverviewState::default();
        for answer in answers {
            assert!(state.start());
            state.finish(answer);
        }
        state
    }

    #[test]
    fn a_start_marks_the_call_as_running() {
        let mut state = OverviewState::default();
        assert!(state.start());
        assert!(state.is_reading);
        assert_eq!(state.shown(EN), None);
    }

    #[test]
    fn a_start_while_reading_changes_nothing() {
        let mut state = after(vec![Ok(answer(1)), Err(timeout())]);
        assert!(state.start());
        let running = state.clone();
        assert!(!state.start());
        assert_eq!(state, running);
    }

    #[test]
    fn a_success_clears_the_error() {
        let state = after(vec![Err(timeout()), Ok(answer(2))]);
        assert_eq!(state.error, None);
        assert_eq!(state.answer, Some(answer(2)));
        assert!(!state.is_reading);
        assert_eq!(state.shown(EN), Some(Ok(&answer(2))));
        assert_eq!(state.stale_error(EN), None);
    }

    #[test]
    fn a_failure_keeps_the_last_answer() {
        let state = after(vec![Ok(answer(1)), Err(timeout())]);
        assert_eq!(state.answer, Some(answer(1)));
        assert_eq!(state.error, Some(timeout()));
        assert!(!state.is_reading);
        assert_eq!(state.shown(EN), Some(Ok(&answer(1))));
        assert_eq!(state.stale_error(EN), Some(EN.texts().common.timeout));
    }

    #[test]
    fn a_failure_without_an_answer_shows_its_words() {
        let state = after(vec![Err(timeout())]);
        assert_eq!(state.shown(EN), Some(Err(EN.texts().common.timeout)));
        assert_eq!(state.stale_error(EN), None);
    }
}
