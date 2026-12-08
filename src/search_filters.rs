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
use crate::list_model::{ModelThread, list_model, qt_count};
use cxx_qt::Threading;
use std::pin::Pin;

/// The model's state: the filters' rows, their number for QML's `count` and how many are on.
#[derive(Default)]
pub struct SearchFiltersRust {
    count: i32,
    enabled_count: i32,
    rows: Vec<FilterRow>,
}

list_model!(qobject::SearchFilters, rows: FilterRow, roles: FilterRole, edited in place);

static MODEL: ModelThread<qobject::SearchFilters> = ModelThread::new();

/// Show a new item's filter rows: the views drop the rows before, and any focus in them.
pub fn replace(rows: Vec<FilterRow>) {
    MODEL.queue(move |model| model.show(rows, qobject::SearchFilters::replace_rows));
}

/// Show the rows of the same item's filters after an edit, changing only the rows that differ.
pub fn update(rows: Vec<FilterRow>) {
    MODEL.queue(move |model| model.show(rows, qobject::SearchFilters::update_rows));
}

impl qobject::SearchFilters {
    /// Show `rows` with `apply`, and how many of them are on.
    fn show(mut self: Pin<&mut Self>, rows: Vec<FilterRow>, apply: fn(Pin<&mut Self>, Vec<FilterRow>)) {
        let enabled = qt_count(enabled_count(&rows));
        apply(self.as_mut(), rows);
        self.set_enabled_count(enabled);
    }
}

impl cxx_qt::Initialize for qobject::SearchFilters {
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store(self.qt_thread());
        // Main.qml makes the model as it loads, before the overlay's first view is set: never
        // while `overlay::set` holds the view this reads.
        self.show(crate::overlay::shown_filter_rows(), qobject::SearchFilters::replace_rows);
    }
}
