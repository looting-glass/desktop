//! `ItemSearch`, the QML list model of an item picker's results (ADR-0001). Each picker makes its
//! own, so the currency window's two fields keep their own results. It searches the items
//! `Market` loaded when QML asks, on the Qt thread; what each row shows is `listed_item_role`'s.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel = crate::list_model::qobject::QAbstractListModel;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        /// How many items were found, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type ItemSearch = super::ItemSearchRust;

        #[cxx_override]
        fn row_count(self: &ItemSearch, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &ItemSearch, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &ItemSearch) -> QHash_i32_QByteArray;

        /// Show the items matching `query`, best fit first.
        #[qinvokable]
        fn search(self: Pin<&mut ItemSearch>, query: &QString);
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut ItemSearch>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut ItemSearch>);
    }
}

use crate::list_model::list_model;
use crate::listed_item_role::ListedItemRole;
use crate::market::{Item, search};
use crate::market_bridge::listed_items;
use cxx_qt_lib::QString;
use std::pin::Pin;

/// Results shown in a picker's list.
const SHOWN: usize = 50;

/// The model's state: the items found, and their number for QML's `count`.
#[derive(Default)]
pub struct ItemSearchRust {
    count: i32,
    rows: Vec<Item>,
}

list_model!(qobject::ItemSearch, rows: Item, roles: ListedItemRole);

impl qobject::ItemSearch {
    fn search(self: Pin<&mut Self>, query: &QString) {
        let found = search::search(&listed_items(), &query.to_string(), SHOWN).into_iter().cloned().collect();
        self.replace_rows(found);
    }
}
