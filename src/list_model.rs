//! What every list model (ADR-0001) shares: the values its roles give QML, and `list_model!`, the
//! safe wrappers around `QAbstractListModel`'s row notifications. Every `unsafe` call of those is
//! written once, here (ADR-0002); models call only the functions `list_model!` gives them.

use crate::bridge::q;
use cxx_qt_lib::QVariant;

/// Qt's first role id for a model's own roles (`Qt::UserRole`); `list_model!` numbers a model's
/// roles from it.
pub const FIRST_ROLE_ID: i32 = 0x0100;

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
macro_rules! list_model {
    ($model:ty, $rows:ident: $row:ty, roles: $role:ty) => {
        impl $model {
            /// The rows under `parent`: all of them under the root, none under a row, as a list
            /// has no children.
            pub fn row_count(&self, parent: &cxx_qt_lib::QModelIndex) -> i32 {
                if parent.is_valid() {
                    return 0;
                }
                i32::try_from(self.$rows.len()).unwrap_or(i32::MAX)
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
