//! `Market`, the QML object behind the currency window. It holds what the window shows and runs
//! the work of `market` on the async runtime; the decisions live in the modules it calls. It sits
//! next to `bridge.rs` rather than in `market/` because cxx-qt takes a QML module's bridges from
//! one directory (QTBUG-93443).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        /// The pinned trades (JSON `[PinnedTrade]`), in pin order.
        #[qproperty(QString, pins)]
        /// The ways to trade (JSON `ConversionView`), or "" with nothing to convert.
        #[qproperty(QString, conversion)]
        /// The route checked on the exchange (JSON `[CheckedStep]`), or "" when not checked.
        #[qproperty(QString, checked)]
        /// What went wrong, in plain words, or "".
        #[qproperty(QString, error)]
        /// Waiting for GGG, poe.ninja or the trade site.
        #[qproperty(bool, busy)]
        type Market = super::MarketRust;

        /// Load the items traded in the current game's league (kept for the hour).
        #[qinvokable]
        fn load(self: Pin<&mut Market>);
        /// The items matching `query` (JSON `[Item]`), most traded first.
        #[qinvokable]
        fn search(self: &Market, query: &QString) -> QString;
        /// Work out the ways to trade `amount` of `have` into `want` (exchange ids).
        #[qinvokable]
        fn convert(self: Pin<&mut Market>, have: &QString, want: &QString, amount: f64);
        /// Forget the conversion: a field was cleared.
        #[qinvokable]
        fn clear(self: Pin<&mut Market>);
        /// Check the route shown on the bulk exchange: a trade API request per step.
        #[qinvokable]
        fn check(self: Pin<&mut Market>);
        /// Pin or unpin the trade of `have` into `want` (exchange ids).
        #[qinvokable]
        fn pin(self: Pin<&mut Market>, have: &QString, want: &QString, on: bool);
    }

    impl cxx_qt::Threading for Market {}
}

use crate::bridge::q;
use crate::config::CurrencyPin;
use crate::market::{self, Item, Latest, Route, Scope, pins, search};
use crate::{config, rt};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde::Serialize;
use std::pin::Pin;
use std::sync::Arc;

/// Search results shown in a dropdown.
const SHOWN: usize = 50;

/// The window's jobs. Each has its own latest request, so a newer one of the same job wins
/// while different jobs don't cancel each other.
#[derive(Clone, Copy)]
enum Job {
    Load,
    Convert,
    Check,
}

/// A job's latest request, and whether it's still running.
#[derive(Default)]
struct JobState {
    latest: Arc<Latest>,
    running: bool,
}

/// Every job's state, one field each, so adding a job can't leave one without.
#[derive(Default)]
struct Jobs {
    load: JobState,
    convert: JobState,
    check: JobState,
}

impl Jobs {
    fn get(&mut self, job: Job) -> &mut JobState {
        match job {
            Job::Load => &mut self.load,
            Job::Convert => &mut self.convert,
            Job::Check => &mut self.check,
        }
    }

    fn any_running(&self) -> bool {
        self.load.running || self.convert.running || self.check.running
    }
}

#[derive(Default)]
pub struct MarketRust {
    pins: QString,
    conversion: QString,
    checked: QString,
    error: QString,
    busy: bool,
    /// What `load` found, for searching and pins.
    items: Arc<Vec<Item>>,
    /// The route shown, which `check` checks.
    route: Option<Route>,
    jobs: Jobs,
}

fn json(value: &impl Serialize) -> QString {
    q(serde_json::to_string(value).unwrap_or_default())
}

/// The user's error message, with the details in the log.
fn shown(e: &anyhow::Error) -> QString {
    log::warn!("currency window: {e:#}");
    q(e.to_string())
}

impl qobject::Market {
    fn load(mut self: Pin<&mut Self>) {
        let scope = Scope::of(&config());
        self.as_mut().run(Job::Load, async move { market::items(&scope).await }, |mut m, found| {
            let (items, error) = match found {
                Ok(items) => (items, QString::default()),
                Err(e) => (Vec::new(), shown(&e)),
            };
            m.as_mut().rust_mut().items = Arc::new(items);
            m.as_mut().set_error(error);
            m.show_pins();
        });
    }

    fn search(&self, query: &QString) -> QString {
        json(&search::search(&self.items, &query.to_string(), SHOWN))
    }

    fn convert(mut self: Pin<&mut Self>, have: &QString, want: &QString, amount: f64) {
        // The old route is about to be replaced: checking it now would spend requests on it.
        self.as_mut().forget(Job::Check);
        self.as_mut().rust_mut().route = None;
        let scope = Scope::of(&config());
        let (have, want) = (have.to_string(), want.to_string());
        let items = self.items.clone();
        self.as_mut().run(Job::Convert, async move { market::convert(&scope, &items, &have, &want, amount).await }, |mut m, found| {
            m.as_mut().set_checked(QString::default());
            match found {
                Ok(converted) => {
                    m.as_mut().rust_mut().route = converted.route;
                    m.as_mut().set_error(QString::default());
                    m.set_conversion(json(&converted.view));
                }
                Err(e) => {
                    m.as_mut().rust_mut().route = None;
                    m.as_mut().set_conversion(QString::default());
                    m.set_error(shown(&e));
                }
            }
        });
    }

    fn clear(mut self: Pin<&mut Self>) {
        self.as_mut().forget(Job::Convert);
        self.as_mut().forget(Job::Check);
        self.as_mut().rust_mut().route = None;
        self.as_mut().set_conversion(QString::default());
        self.as_mut().set_checked(QString::default());
        self.as_mut().set_error(QString::default());
    }

    fn check(mut self: Pin<&mut Self>) {
        let Some(route) = self.route.clone() else { return };
        let scope = Scope::of(&config());
        self.as_mut().run(Job::Check, async move { market::check(&scope, &route).await }, |mut m, found| match found {
            Ok(steps) => {
                m.as_mut().set_error(QString::default());
                m.set_checked(json(&steps));
            }
            Err(e) => m.set_error(shown(&e)),
        });
    }

    fn pin(self: Pin<&mut Self>, have: &QString, want: &QString, on: bool) {
        {
            let mut c = crate::CONFIG.lock().unwrap();
            let game = c.game;
            let pin = CurrencyPin { have: have.to_string(), want: want.to_string() };
            c.game_cfg_mut(game).pin_currency(pin, on);
        }
        let thread = self.qt_thread();
        self.show_pins();
        // Writing config.toml is file I/O: off the Qt thread, reporting back only a failure. It
        // saves the config as it is at its turn, so two quick pins can't be written out of order.
        rt().spawn_blocking(move || {
            if let Err(e) = crate::config::Config::save_current(config) {
                let e = e.context("Couldn't save the pin");
                let _ = thread.queue(move |m| m.set_error(shown(&e)));
            }
        });
    }

    fn show_pins(self: Pin<&mut Self>) {
        let cfg = config();
        let pins = &cfg.game_cfg(cfg.game).currency_pins;
        let shown = json(&pins::pinned(&self.items, pins));
        self.set_pins(shown);
    }

    /// Run `work` for `job` on the async runtime, then hand its result to `done` on the Qt
    /// thread, unless a newer request of the same job was made meanwhile.
    fn run<T, W, D>(mut self: Pin<&mut Self>, job: Job, work: W, done: D)
    where
        T: Send + 'static,
        W: Future<Output = T> + Send + 'static,
        D: FnOnce(Pin<&mut Self>, T) + Send + 'static,
    {
        let latest = self.as_mut().rust_mut().jobs.get(job).latest.clone();
        let ticket = latest.next();
        self.as_mut().set_running(job, true);
        let thread = self.qt_thread();
        rt().spawn(async move {
            let result = work.await;
            let _ = thread.queue(move |mut m| {
                if latest.is_current(ticket) {
                    m.as_mut().set_running(job, false);
                    done(m, result);
                }
            });
        });
    }

    /// Drop the answer of `job`'s running request, if any.
    fn forget(mut self: Pin<&mut Self>, job: Job) {
        self.as_mut().rust_mut().jobs.get(job).latest.next();
        self.as_mut().set_running(job, false);
    }

    fn set_running(mut self: Pin<&mut Self>, job: Job, on: bool) {
        self.as_mut().rust_mut().jobs.get(job).running = on;
        let busy = self.jobs.any_running();
        self.set_busy(busy);
    }
}
