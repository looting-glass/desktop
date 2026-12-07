//! `PinnedTrades`, the QML list model of the trades pinned in the currency window's sidebar
//! (ADR-0001). It holds the pinned trades matched to the items traded right now, replaced whole by
//! `market_bridge.rs` whenever the items or the pins change; what each row shows is
//! `pinned_trade_role`'s.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel = crate::list_model::qobject::QAbstractListModel;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_singleton]
        /// How many trades are pinned, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type PinnedTrades = super::PinnedTradesRust;

        #[cxx_override]
        fn row_count(self: &PinnedTrades, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &PinnedTrades, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &PinnedTrades) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut PinnedTrades>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut PinnedTrades>);
    }

    impl cxx_qt::Threading for PinnedTrades {}
    impl cxx_qt::Initialize for PinnedTrades {}
}

use crate::list_model::{ModelThread, list_model};
use crate::market::pins::PinnedTrade;
use crate::pinned_trade_role::PinnedTradeRole;
use cxx_qt::Threading;
use std::pin::Pin;

/// The model's state: the pinned trades it shows, and their number for QML's `count`.
#[derive(Default)]
pub struct PinnedTradesRust {
    count: i32,
    rows: Vec<PinnedTrade>,
}

list_model!(qobject::PinnedTrades, rows: PinnedTrade, roles: PinnedTradeRole);

static MODEL: ModelThread<qobject::PinnedTrades> = ModelThread::new();

/// Show `trades`.
pub fn replace(trades: Vec<PinnedTrade>) {
    MODEL.queue(move |model| model.replace_rows(trades));
}

impl cxx_qt::Initialize for qobject::PinnedTrades {
    // Nothing to load: the pins show once `Market` has loaded the items they're matched to. QML
    // makes this model with the currency window, whose delegates bind to it, and `Market.load`
    // starts only as the window opens, so the model is there before its first rows are.
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store(self.qt_thread());
    }
}
