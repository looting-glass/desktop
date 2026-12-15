//! `PaneMods`, the QML list model of the mod lines the item pane shows (ADR-0001). It holds a copy
//! of the open listing's lines, replaced whole by `overlay.rs` whenever another listing opens; what
//! each row shows is `pane_mod_role`'s.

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
        /// How many mod lines there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type PaneMods = super::PaneModsRust;

        #[cxx_override]
        fn row_count(self: &PaneMods, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &PaneMods, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &PaneMods) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut PaneMods>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut PaneMods>);
    }

    impl cxx_qt::Threading for PaneMods {}
    impl cxx_qt::Initialize for PaneMods {}
}

use crate::item_pane::PaneMod;
use crate::list_model::{ModelThread, list_model};
use crate::pane_mod_role::PaneModRole;
use cxx_qt::Threading;
use std::pin::Pin;

/// The model's state: the lines it shows, and their number for QML's `count`.
#[derive(Default)]
pub struct PaneModsRust {
    count: i32,
    rows: Vec<PaneMod>,
}

list_model!(qobject::PaneMods, rows: PaneMod, roles: PaneModRole);

static MODEL: ModelThread<qobject::PaneMods> = ModelThread::new();

/// Show `lines`.
pub fn replace(lines: Vec<PaneMod>) {
    MODEL.queue(move |model| model.replace_rows(lines));
}

impl cxx_qt::Initialize for qobject::PaneMods {
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store_and_load(self.qt_thread(), |model| model.replace_rows(crate::overlay::shown_pane_mods()));
    }
}
