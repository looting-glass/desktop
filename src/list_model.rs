//! What every list model (ADR-0001) shares: its base class, its Qt thread (`ModelThread`), the
//! values its roles give QML, how its rows change (`RowsChange`), and `list_model!`, the safe wrappers around `QAbstractListModel`'s
//! row notifications. Every `unsafe` call of those is written once, here (ADR-0002); models call
//! only the functions `list_model!` gives them.

use crate::bridge::q;
use cxx_qt::{CxxQtThread, Threading};
use cxx_qt_lib::QVariant;
use std::ops::RangeInclusive;
use std::pin::Pin;
use std::sync::{Mutex, OnceLock};

/// Every model's base class, declared once for all of them: cxx-qt names the casts it generates
/// for a C++ class after the class alone, so a second bridge declaring it would define them again
/// and fail to link. A model's bridge refers to it as
/// `type QAbstractListModel = crate::list_model::qobject::QAbstractListModel;`.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractListModel>);
        #[qobject]
        type QAbstractListModel;
    }
}

/// A model's Qt thread, stored when QML makes the model (QML makes a singleton the first time it's
/// used), so the Rust code that changes what the model shows can reach it there.
pub struct ModelThread<T: Threading>(OnceLock<Mutex<CxxQtThread<T>>>);

impl<T: Threading> ModelThread<T> {
    pub const fn new() -> Self {
        ModelThread(OnceLock::new())
    }

    /// Keep the model's thread, from its `Initialize`.
    pub fn store(&self, thread: CxxQtThread<T>) {
        let _ = self.0.set(Mutex::new(thread));
    }

    /// Run `change` on the model, on the Qt thread. Before QML has made the model there's no one
    /// to tell: it loads what's shown when it's made.
    pub fn queue(&self, change: impl FnOnce(Pin<&mut T>) + Send + 'static) {
        if let Some(thread) = self.0.get() {
            let _ = thread.lock().unwrap().queue(change);
        }
    }
}

/// Qt's first role id for a model's own roles (`Qt::UserRole`); `list_model!` numbers a model's
/// roles from it.
pub const FIRST_ROLE_ID: i32 = 0x0100;

/// A count or a row number for QML, which counts in `int`.
pub fn qt_count(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// What one role of a row gives QML, which a delegate reads as a `required property`.
#[derive(Debug, PartialEq)]
pub enum RoleValue<'a> {
    Text(&'a str),
    Number(u64),
    Flag(bool),
}

impl From<RoleValue<'_>> for QVariant {
    fn from(value: RoleValue<'_>) -> Self {
        match value {
            RoleValue::Text(text) => QVariant::from(&q(text)),
            RoleValue::Number(number) => QVariant::from(&number),
            RoleValue::Flag(flag) => QVariant::from(&flag),
        }
    }
}

/// `list_model!(Model, rows: Row, roles: Role)` makes the cxx-qt `Model` a list of the `Vec<Row>`
/// in its Rust struct's field `rows`, with `Role`'s roles, by giving it:
/// - `row_count`, `data` and `role_names`, the `QAbstractListModel` overrides its bridge declares
///   (`#[cxx_override]`), which read the rows and number the roles from `FIRST_ROLE_ID` in the
///   order of `Role::ALL`;
/// - `replace_rows`, which replaces every row in a model reset and sets the model's `count`.
///
/// `Role` is a `named_enum!` (its names are the role names QML binds to) with a
/// `fn value(self, &Row) -> RoleValue`. The bridge also declares the `count` property and
/// `beginResetModel`/`endResetModel` as `#[inherit] unsafe fn begin_reset_model`/`end_reset_model`.
///
/// `list_model!(Model, rows: Row, roles: Role, edited in place)` also gives it `update_rows`, for
/// a list whose rows are edited: it tells the views what `RowsChange::between` the rows shown and
/// the new ones says. The bridge then also declares `index` (`#[inherit] fn index`) and the
/// `dataChanged` signal (`#[inherit] #[qsignal] fn data_changed`).
macro_rules! list_model {
    ($model:ty, $rows:ident: $row:ty, roles: $role:ty, edited in place) => {
        $crate::list_model::list_model!($model, $rows: $row, roles: $role);

        impl $model {
            /// Show `rows` with the smallest notification that's true: none for the same rows,
            /// `dataChanged` over the rows edited, so the views keep their delegates (and the focus
            /// in them), and a reset when rows came or went.
            pub fn update_rows(mut self: std::pin::Pin<&mut Self>, rows: Vec<$row>) {
                match $crate::list_model::RowsChange::between(&self.$rows, &rows) {
                    None => {}
                    Some($crate::list_model::RowsChange::Replaced) => self.replace_rows(rows),
                    Some($crate::list_model::RowsChange::Edited(span)) => {
                        cxx_qt::CxxQtType::rust_mut(self.as_mut()).$rows = rows;
                        let root = cxx_qt_lib::QModelIndex::default();
                        let index = |row: &usize| self.index($crate::list_model::qt_count(*row), 0, &root);
                        let (first, last) = (index(span.start()), index(span.end()));
                        // No roles named: any of an edited row's roles may have changed.
                        self.data_changed(&first, &last, &cxx_qt_lib::QList::default());
                    }
                }
            }
        }
    };
    ($model:ty, $rows:ident: $row:ty, roles: $role:ty) => {
        impl $model {
            /// The rows under `parent`: all of them under the root, none under a row, as a list
            /// has no children.
            pub fn row_count(&self, parent: &cxx_qt_lib::QModelIndex) -> i32 {
                if parent.is_valid() {
                    return 0;
                }
                $crate::list_model::qt_count(self.$rows.len())
            }

            /// An empty value for a row out of range (Qt asks with -1 for no row) or a role that
            /// isn't the model's own.
            pub fn data(&self, index: &cxx_qt_lib::QModelIndex, role: i32) -> cxx_qt_lib::QVariant {
                let row = usize::try_from(index.row()).ok().and_then(|row| self.$rows.get(row));
                let role = role
                    .checked_sub($crate::list_model::FIRST_ROLE_ID)
                    .and_then(|role| usize::try_from(role).ok())
                    .and_then(|role| <$role>::ALL.get(role));
                match (row, role) {
                    (Some(row), Some(role)) => role.value(row).into(),
                    _ => cxx_qt_lib::QVariant::default(),
                }
            }

            /// The roles' ids and the names QML binds to.
            pub fn role_names(&self) -> cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray> {
                let mut names = cxx_qt_lib::QHash::default();
                for (id, role) in ($crate::list_model::FIRST_ROLE_ID..).zip(<$role>::ALL) {
                    names.insert(id, cxx_qt_lib::QByteArray::from(role.name()));
                }
                names
            }

            /// Replace every row with `rows`: the views drop their delegates and make new ones.
            pub fn replace_rows(mut self: std::pin::Pin<&mut Self>, rows: Vec<$row>) {
                // SAFETY: the reset begun here is ended right below, with nothing in between that
                // can return early or panic, and the rows change only inside it, as Qt requires.
                unsafe { self.as_mut().begin_reset_model() };
                cxx_qt::CxxQtType::rust_mut(self.as_mut()).$rows = rows;
                // SAFETY: ends the reset begun above.
                unsafe { self.as_mut().end_reset_model() };
                let count = self.row_count(&cxx_qt_lib::QModelIndex::default());
                self.set_count(count);
            }
        }
    };
}

pub(crate) use list_model;

/// How a list model's rows change from one list to the next, which says what its views are told.
#[derive(Debug, PartialEq, Eq)]
pub enum RowsChange {
    /// Rows changed in place, from the first to the last of this span: `dataChanged`, so the views
    /// keep their delegates.
    Edited(RangeInclusive<usize>),
    /// Rows came or went: a reset.
    Replaced,
}

impl RowsChange {
    /// What changed from `before` to `after`: nothing for the same rows, the span from the first
    /// row that differs to the last when there are as many rows, a new list when there aren't.
    pub fn between<T: PartialEq>(before: &[T], after: &[T]) -> Option<RowsChange> {
        if before.len() != after.len() {
            return Some(RowsChange::Replaced);
        }
        let differs = |(row, (before, after)): (usize, (&T, &T))| (before != after).then_some(row);
        let mut changed = before.iter().zip(after).enumerate().filter_map(differs);
        let first = changed.next()?;
        let last = changed.last().unwrap_or(first);
        Some(RowsChange::Edited(first..=last))
    }
}
