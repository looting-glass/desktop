//! `SearchFilters`, the QML list model of the spec's filters the overlay shows (ADR-0001). It holds
//! a copy of the overlay view's filter rows, updated by `overlay.rs` whenever they change; what
//! each row shows is `filter_row`'s and `filter_role`'s.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel = crate::list_model::qobject::QAbstractListModel;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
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
        /// How many filters there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        /// How many of them are on.
        #[qproperty(i32, enabled_count)]
        type SearchFilters = super::SearchFiltersRust;

        #[cxx_override]
        fn row_count(self: &SearchFilters, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &SearchFilters, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &SearchFilters) -> QHash_i32_QByteArray;
    }

    // Safe to call, though cxx-qt asks for an `unsafe` block to declare inherited methods that are:
    // the block vouches that their signatures match Qt's. Called only by `list_model!`'s
    // `update_rows`.
    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[inherit]
        fn index(self: &SearchFilters, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
        #[inherit]
        #[qsignal]
        fn data_changed(self: Pin<&mut SearchFilters>, top_left: &QModelIndex, bottom_right: &QModelIndex, roles: &QList_i32);
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut SearchFilters>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut SearchFilters>);
    }

    impl cxx_qt::Threading for SearchFilters {}
    impl cxx_qt::Initialize for SearchFilters {}
}

use crate::filter_role::FilterRole;
use crate::filter_row::{FilterRow, enabled_count};
use crate::list_model::{list_model, qt_count};
use cxx_qt::{CxxQtThread, Threading};
use std::pin::Pin;
use std::sync::{Mutex, OnceLock};

/// The model's state: the filters' rows, their number for QML's `count` and how many are on.
#[derive(Default)]
pub struct SearchFiltersRust {
    count: i32,
    enabled_count: i32,
    rows: Vec<FilterRow>,
}

list_model!(qobject::SearchFilters, rows: FilterRow, roles: FilterRole, edited in place);

/// The model's Qt thread, stored when QML first uses `SearchFilters`.
static MODEL: OnceLock<Mutex<CxxQtThread<qobject::SearchFilters>>> = OnceLock::new();

/// Show `rows`, on the Qt thread. Before QML has made the model there's no one to tell: it loads
/// the rows shown when it's made.
pub fn update(rows: Vec<FilterRow>) {
    if let Some(thread) = MODEL.get() {
        let _ = thread.lock().unwrap().queue(move |model| model.show(rows));
    }
}

impl qobject::SearchFilters {
    /// Show `rows`, and how many of them are on.
    fn show(mut self: Pin<&mut Self>, rows: Vec<FilterRow>) {
        let enabled = qt_count(enabled_count(&rows));
        self.as_mut().update_rows(rows);
        self.set_enabled_count(enabled);
    }
}

impl cxx_qt::Initialize for qobject::SearchFilters {
    fn initialize(self: Pin<&mut Self>) {
        let _ = MODEL.set(Mutex::new(self.qt_thread()));
        self.show(crate::overlay::shown_filter_rows());
    }
}
