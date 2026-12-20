//! `TrayClicks`, the QML list model of the windows a click on the tray icon can open (ADR-0001),
//! which Settings → Shortcuts offers in its box. The windows are `TrayClick`'s and never change,
//! so the model fills itself when QML makes it; what each row shows is `tray_click_role`'s.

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
        /// How many windows there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type TrayClicks = super::TrayClicksRust;

        #[cxx_override]
        fn row_count(self: &TrayClicks, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &TrayClicks, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &TrayClicks) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut TrayClicks>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut TrayClicks>);
    }

    impl cxx_qt::Initialize for TrayClicks {}
}

use crate::list_model::list_model;
use crate::tray_click::TrayClick;
use crate::tray_click_role::TrayClickRole;
use std::pin::Pin;

/// The model's state: the windows it offers, and their number for QML's `count`.
#[derive(Default)]
pub struct TrayClicksRust {
    count: i32,
    rows: Vec<TrayClick>,
}

list_model!(qobject::TrayClicks, rows: TrayClick, roles: TrayClickRole);

impl cxx_qt::Initialize for qobject::TrayClicks {
    // Filled here, not queued like the other models: the windows are a constant, so there's no
    // shared state whose lock QML could be holding while it makes the model.
    fn initialize(self: Pin<&mut Self>) {
        self.replace_rows(TrayClick::ALL.to_vec());
    }
}
