//! `ShortcutRows`, the QML list model of the shortcuts *Settings → Shortcuts* lists (ADR-0001),
//! with the list's single values as properties. It shows the desktop's `ShortcutList`, replaced
//! whole each time the shortcuts are listed anew; what each row shows is `shortcut_role`'s.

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
        #[qml_singleton]
        /// How many shortcuts there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        /// The keys can be changed in the settings window itself.
        #[qproperty(bool, editable_here)]
        /// The game shortcuts take their keys only while the game is in front.
        #[qproperty(bool, game_only)]
        /// How to bind the keys, as JSON (`platform::BindHelp`).
        #[qproperty(QString, bind_help)]
        /// Hyprland's file of binds as JSON (`platform::ShortcutFile`), or empty for none.
        #[qproperty(QString, file)]
        /// Why the shortcuts couldn't be listed or set up, or empty.
        #[qproperty(QString, error)]
        type ShortcutRows = super::ShortcutRowsRust;

        #[cxx_override]
        fn row_count(self: &ShortcutRows, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &ShortcutRows, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &ShortcutRows) -> QHash_i32_QByteArray;
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut ShortcutRows>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut ShortcutRows>);
    }

    impl cxx_qt::Threading for ShortcutRows {}
    impl cxx_qt::Initialize for ShortcutRows {}
}

use crate::bridge::q;
use crate::list_model::{ModelThread, list_model};
use crate::platform::ShortcutList;
use crate::shortcut_list::ShortcutRow;
use crate::shortcut_role::ShortcutRole;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use std::pin::Pin;

/// The model's state: the shortcuts' rows, their number for QML's `count`, and the list's single
/// values.
#[derive(Default)]
pub struct ShortcutRowsRust {
    count: i32,
    editable_here: bool,
    game_only: bool,
    bind_help: QString,
    file: QString,
    error: QString,
    rows: Vec<ShortcutRow>,
}

list_model!(qobject::ShortcutRows, rows: ShortcutRow, roles: ShortcutRole);

static MODEL: ModelThread<qobject::ShortcutRows> = ModelThread::new();

/// Show `list`, the shortcuts as the desktop lists them now. Its rows hold no text being typed, so
/// a reset loses nothing.
pub fn replace(list: ShortcutList) {
    MODEL.queue(move |model| model.show(list));
}

impl qobject::ShortcutRows {
    /// Show `list`: its single values, then its rows, in a reset.
    fn show(mut self: Pin<&mut Self>, list: ShortcutList) {
        self.as_mut().set_editable_here(list.editable_here);
        self.as_mut().set_game_only(list.game_only);
        self.as_mut().set_bind_help(json(&list.bind_help));
        self.as_mut().set_file(list.file.as_ref().map(json).unwrap_or_default());
        self.as_mut().set_error(q(&list.error));
        self.replace_rows(list.rows);
    }
}

/// A single value as JSON for QML, which can't fail for these plain structs of text and flags.
fn json(value: &impl serde::Serialize) -> QString {
    q(serde_json::to_string(value).unwrap_or_default())
}

impl cxx_qt::Initialize for qobject::ShortcutRows {
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store(self.qt_thread());
        // Nothing to load yet: Settings makes the model as its window loads, and lists the
        // shortcuts (`Backend.refreshShortcuts`) each time it opens, after that.
    }
}
