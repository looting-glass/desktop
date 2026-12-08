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
        /// The ways to trade (JSON `ConversionView`), or "" with nothing to convert.
        #[qproperty(QString, conversion)]
        /// What went wrong, in plain words, or "".
        #[qproperty(QString, error)]
        /// Waiting for GGG, poe.ninja or the trade site.
        #[qproperty(bool, busy)]
        type Market = super::MarketRust;

        /// Load the items traded in the current game's league (kept for the hour).
        #[qinvokable]
        fn load(self: Pin<&mut Market>);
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
        /// Whether the trade of `have` into `want` (exchange ids) is pinned.
        #[qinvokable]
        fn is_pinned(self: &Market, have: &QString, want: &QString) -> bool;
        /// The item with exchange id `id` (JSON `Item`), or `null` for one not traded right now.
        #[qinvokable]
        fn item(self: &Market, id: &QString) -> QString;
        /// The item that best fits `query` (JSON `Item`), or `null` for none: what a picker's
        /// search would list first.
        #[qinvokable]
        fn best_match(self: &Market, query: &QString) -> QString;

        /// The pinned trades changed (`PinnedTrades` shows them): `isPinned` may answer otherwise.
        #[qsignal]
        fn pinned_trades_changed(self: Pin<&mut Market>);
    }

    impl cxx_qt::Threading for Market {}
}

use crate::bridge::{json, q};
use crate::config::{Config, CurrencyPin};
use crate::market::{self, Item, Latest, Route, Scope, pins, search};
use crate::{checked_route_model, pinned_trades_model, rt};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use std::pin::Pin;
use std::sync::{Arc, LazyLock, Mutex};

/// What `Market.load` found last. Kept here rather than on the `Market` object so that each
/// picker's `ItemSearch` reads the same list: `Market` replaces it whole, and a reader holds its
/// own `Arc` of the list it got, never a copy.
static LISTED: LazyLock<Mutex<Arc<Vec<Item>>>> = LazyLock::new(Mutex::default);

/// The items traded right now, as `Market.load` found them, for searching, pins and the fields.
pub fn listed_items() -> Arc<Vec<Item>> {
    LISTED.lock().unwrap().clone()
}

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
    conversion: QString,
    error: QString,
    busy: bool,
    /// The route shown, which `check` checks.
    route: Option<Route>,
    jobs: Jobs,
}

/// The user's error message, with the details in the log.
fn shown(e: &anyhow::Error) -> QString {
    log::warn!("currency window: {e:#}");
    q(e.to_string())
}

impl qobject::Market {
    fn load(mut self: Pin<&mut Self>) {
        let scope = Scope::of(&Config::current());
        self.as_mut().run(Job::Load, async move { market::items(&scope).await }, |mut m, found| {
            let (items, error) = match found {
                Ok(items) => (items, QString::default()),
                Err(e) => (Vec::new(), shown(&e)),
            };
            *LISTED.lock().unwrap() = Arc::new(items);
            m.as_mut().set_error(error);
            m.show_pins();
        });
    }

    fn convert(mut self: Pin<&mut Self>, have: &QString, want: &QString, amount: f64) {
        // The old route is about to be replaced: checking it now would spend requests on it.
        self.as_mut().forget(Job::Check);
        self.as_mut().rust_mut().route = None;
        let scope = Scope::of(&Config::current());
        let (have, want) = (have.to_string(), want.to_string());
        let items = listed_items();
        self.as_mut().run(Job::Convert, async move { market::convert(&scope, &items, &have, &want, amount).await }, |mut m, found| {
            checked_route_model::clear();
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
        checked_route_model::clear();
        self.as_mut().set_error(QString::default());
    }

    fn check(mut self: Pin<&mut Self>) {
        let Some(route) = self.route.clone() else { return };
        let scope = Scope::of(&Config::current());
        self.as_mut().run(Job::Check, async move { market::check(&scope, &route).await }, |m, found| match found {
            Ok(steps) => {
                checked_route_model::replace(steps);
                m.set_error(QString::default());
            }
            Err(e) => m.set_error(shown(&e)),
        });
    }

    fn pin(self: Pin<&mut Self>, have: &QString, want: &QString, on: bool) {
        let pin = CurrencyPin { have: have.to_string(), want: want.to_string() };
        let thread = self.qt_thread();
        rt().spawn(async move {
            let saved = Config::update(|c| {
                let game = c.game;
                c.game_cfg_mut(game).pin_currency(pin, on);
            });
            let saved = saved.await;
            let _ = thread.queue(move |mut m| {
                m.as_mut().show_pins();
                if let Err(e) = saved {
                    m.set_error(shown(&e.context("Couldn't save the pin")));
                }
            });
        });
    }

    fn is_pinned(&self, have: &QString, want: &QString) -> bool {
        let cfg = Config::current();
        pins::is_pinned(&cfg.game_cfg(cfg.game).currency_pins, &have.to_string(), &want.to_string())
    }

    fn item(&self, id: &QString) -> QString {
        json(&market::listed_item(&listed_items(), &id.to_string()))
    }

    fn best_match(&self, query: &QString) -> QString {
        json(&search::search(&listed_items(), &query.to_string(), 1).first())
    }

    fn show_pins(self: Pin<&mut Self>) {
        let cfg = Config::current();
        pinned_trades_model::replace(pins::pinned(&listed_items(), &cfg.game_cfg(cfg.game).currency_pins));
        self.pinned_trades_changed();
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
