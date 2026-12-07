//! `ChatCommands`, the QML list model of the player's own chat commands being edited in
//! *Settings → Shortcuts* (ADR-0001). Settings loads them from the config as it opens and on
//! Discard, edits them here one row at a time, and takes them back to save; their keys follow each
//! listing of the shortcuts. What each row shows and each edit does is `chat_command_row`'s.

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
        /// How many commands there are, for QML (the model's `rowCount` isn't a property).
        #[qproperty(i32, count)]
        type ChatCommands = super::ChatCommandsRust;

        #[cxx_override]
        fn row_count(self: &ChatCommands, parent: &QModelIndex) -> i32;
        #[cxx_override]
        fn data(self: &ChatCommands, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        fn role_names(self: &ChatCommands) -> QHash_i32_QByteArray;

        /// The saved commands, from the config.
        #[qinvokable]
        fn load(self: Pin<&mut ChatCommands>);
        /// A new command with an empty line, after the others.
        #[qinvokable]
        fn add(self: Pin<&mut ChatCommands>);
        /// Delete the command in row `index`.
        #[qinvokable]
        fn remove(self: Pin<&mut ChatCommands>, index: i32);
        /// The line typed in row `index`.
        #[qinvokable]
        fn set_line(self: Pin<&mut ChatCommands>, index: i32, line: &QString);
        /// The commands for Save, as the JSON list of the config's `chat.commands`.
        #[qinvokable]
        fn commands(self: &ChatCommands) -> QString;
    }

    // Safe to call, though cxx-qt asks for an `unsafe` block to declare inherited methods that are:
    // the block vouches that their signatures match Qt's. Called only by `list_model!`'s wrappers.
    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[inherit]
        fn index(self: &ChatCommands, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
        #[inherit]
        #[qsignal]
        fn data_changed(self: Pin<&mut ChatCommands>, top_left: &QModelIndex, bottom_right: &QModelIndex, roles: &QList_i32);
    }

    // Called only by `list_model!`'s safe wrappers (ADR-0002).
    #[auto_cxx_name]
    extern "RustQt" {
        #[inherit]
        unsafe fn begin_reset_model(self: Pin<&mut ChatCommands>);
        #[inherit]
        unsafe fn end_reset_model(self: Pin<&mut ChatCommands>);
        #[inherit]
        unsafe fn begin_insert_rows(self: Pin<&mut ChatCommands>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        unsafe fn end_insert_rows(self: Pin<&mut ChatCommands>);
        #[inherit]
        unsafe fn begin_remove_rows(self: Pin<&mut ChatCommands>, parent: &QModelIndex, first: i32, last: i32);
        #[inherit]
        unsafe fn end_remove_rows(self: Pin<&mut ChatCommands>);
    }

    impl cxx_qt::Threading for ChatCommands {}
    impl cxx_qt::Initialize for ChatCommands {}
}

use crate::bridge::q;
use crate::chat_command_role::ChatCommandRole;
use crate::chat_command_row::{self, ChatCommandRow};
use crate::config::Config;
use crate::list_model::{ModelThread, list_model};
use crate::shortcut_list::ShortcutRow;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use std::pin::Pin;

/// The model's state: the commands' rows, their number for QML's `count`, and the shortcuts as
/// listed last, which hold the saved commands' keys.
#[derive(Default)]
pub struct ChatCommandsRust {
    count: i32,
    rows: Vec<ChatCommandRow>,
    shortcuts: Vec<ShortcutRow>,
}

list_model!(qobject::ChatCommands, rows: ChatCommandRow, roles: ChatCommandRole, edited row by row);

static MODEL: ModelThread<qobject::ChatCommands> = ModelThread::new();

/// Show the keys of `shortcuts`, listed anew, on the commands whose keys changed.
pub fn show_keys(shortcuts: Vec<ShortcutRow>) {
    MODEL.queue(move |mut model| {
        for edit in chat_command_row::refresh_keys(&model.rows, &shortcuts) {
            model.as_mut().edit_row(edit);
        }
        cxx_qt::CxxQtType::rust_mut(model).shortcuts = shortcuts;
    });
}

/// The row `index` from QML, which counts from 0; none, logged, for a negative one.
fn row(index: i32) -> Option<usize> {
    usize::try_from(index).inspect_err(|_| log::error!("chat command row {index} from Settings")).ok()
}

impl qobject::ChatCommands {
    fn load(self: Pin<&mut Self>) {
        let rows = ChatCommandRow::list(&Config::current().chat, &self.shortcuts);
        self.replace_rows(rows);
    }

    fn add(self: Pin<&mut Self>) {
        let edit = chat_command_row::add(&self.rows);
        self.edit_row(edit);
    }

    fn remove(self: Pin<&mut Self>, index: i32) {
        if let Some(edit) = row(index).and_then(|at| chat_command_row::remove(&self.rows, at)) {
            self.edit_row(edit);
        }
    }

    fn set_line(self: Pin<&mut Self>, index: i32, line: &QString) {
        if let Some(edit) = row(index).and_then(|at| chat_command_row::set_line(&self.rows, at, &line.to_string())) {
            self.edit_row(edit);
        }
    }

    fn commands(&self) -> QString {
        q(serde_json::to_string(&chat_command_row::commands(&self.rows)).unwrap_or_default())
    }
}

impl cxx_qt::Initialize for qobject::ChatCommands {
    fn initialize(self: Pin<&mut Self>) {
        MODEL.store(self.qt_thread());
        // Nothing to load yet: Settings makes the model as its window loads, and loads the
        // commands (`load`) each time it opens, after that.
    }
}
