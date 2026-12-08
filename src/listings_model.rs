//! `Listings`, the QML list model of the listings the overlay shows (ADR-0001). It holds a copy of
//! the overlay view's listings, replaced whole by `overlay.rs` whenever they change; what each row
//! shows is `listing_role`'s.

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
        /// How many listings there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type Listings = super::ListingsRust;

        #[cxx_override]
        fn row_count(self: &Listings, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &Listings, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &Listings) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut Listings>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut Listings>);
    }

    impl cxx_qt::Threading for Listings {}
    impl cxx_qt::Initialize for Listings {}
}

use crate::list_model::{ModelThread, list_model};
use crate::listing_role::ListingRole;
use crate::trade::Listing;
use cxx_qt::Threading;
use std::pin::Pin;

/// The model's state: the listings it shows, and their number for QML's `count`.
#[derive(Default)]
pub struct ListingsRust {
    count: i32,
    rows: Vec<Listing>,
}

list_model!(qobject::Listings, rows: Listing, roles: ListingRole);

static MODEL: ModelThread<qobject::Listings> = ModelThread::new();

/// Show `listings`.
pub fn replace(listings: Vec<Listing>) {
    MODEL.queue(move |model| model.replace_rows(listings));
}

impl cxx_qt::Initialize for qobject::Listings {
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store_and_load(self.qt_thread(), |model| model.replace_rows(crate::overlay::shown_listings()));
    }
}
