//! `CheckedRoute`, the QML list model of the route last checked on the bulk exchange, step by step
//! (ADR-0001). It's replaced whole by `market_bridge.rs` when a check comes back, and emptied when
//! the conversion it checked is gone; what each row shows is `checked_step_role`'s.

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
        /// How many steps were checked, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type CheckedRoute = super::CheckedRouteRust;

        #[cxx_override]
        fn row_count(self: &CheckedRoute, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &CheckedRoute, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &CheckedRoute) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut CheckedRoute>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut CheckedRoute>);
    }

    impl cxx_qt::Threading for CheckedRoute {}
    impl cxx_qt::Initialize for CheckedRoute {}
}

use crate::checked_step_role::CheckedStepRole;
use crate::list_model::{ModelThread, list_model};
use crate::market::CheckedStep;
use cxx_qt::Threading;
use std::pin::Pin;

/// The model's state: the steps it shows, and their number for QML's `count`.
#[derive(Default)]
pub struct CheckedRouteRust {
    count: i32,
    rows: Vec<CheckedStep>,
}

list_model!(qobject::CheckedRoute, rows: CheckedStep, roles: CheckedStepRole);

static MODEL: ModelThread<qobject::CheckedRoute> = ModelThread::new();

/// Show `steps`, the route just checked.
pub fn replace(steps: Vec<CheckedStep>) {
    MODEL.queue(move |model| model.replace_rows(steps));
}

/// Show no steps: the route they checked is gone.
pub fn clear() {
    replace(Vec::new());
}

impl cxx_qt::Initialize for qobject::CheckedRoute {
    // Nothing to load: QML makes this model with the currency window, and a route is checked only
    // when asked there, so the model is there before its first rows are.
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store(self.qt_thread());
    }
}
