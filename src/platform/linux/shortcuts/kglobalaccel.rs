//! KDE's global shortcut service (kglobalaccel, on D-Bus): read and change the keys of the
//! shortcuts Looting Glass registered through the GlobalShortcuts portal, so they can be edited
//! in our own settings window. The same calls System Settings uses; changes show up there too.
//! Keys are Qt key combinations (`qt_keys`).

use super::qt_keys::key_text;
use crate::platform::BindHelp;
use anyhow::{Context, Result, bail};
use ashpd::zbus::Connection;

const SERVICE: &str = "org.kde.kglobalaccel";
const IFACE: &str = "org.kde.KGlobalAccel";
const COMPONENT: &str = crate::platform::linux::APP_ID;
const COMPONENT_NAME: &str = "Looting Glass";

/// `(actionUnique, actionFriendly, componentUnique, componentFriendly, contextUnique,
/// contextFriendly, keys, defaultKeys)`, kglobalaccel's KGlobalShortcutInfo on D-Bus.
type Info = (String, String, String, String, String, String, Vec<i32>, Vec<i32>);

async fn conn() -> Result<Connection> {
    Ok(Connection::session().await?)
}

fn action_id(id: &str, description: &str) -> Vec<String> {
    vec![COMPONENT.into(), id.into(), COMPONENT_NAME.into(), description.into()]
}

/// Our shortcuts as (id, description, keys); fails when kglobalaccel isn't running (not KDE)
/// or doesn't know our component yet.
pub async fn list() -> Result<Vec<(String, String, Vec<i32>)>> {
    let c = conn().await?;
    let reply = c
        .call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "getComponent", &(COMPONENT,))
        .await
        .context("kglobalaccel getComponent")?;
    let path: ashpd::zbus::OwnedObjectPath = reply.body().deserialize()?;
    let reply = c
        .call_method(Some(SERVICE), path.as_str(), Some("org.kde.kglobalaccel.Component"), "allShortcutInfos", &())
        .await
        .context("kglobalaccel allShortcutInfos")?;
    let infos: Vec<Info> = reply.body().deserialize()?;
    Ok(infos.into_iter().map(|i| (i.0, i.1, i.6.into_iter().filter(|k| *k != 0).collect())).collect())
}

/// Another shortcut using `key`, if any: (who, e.g. "Session Management: Lock Session", its info).
async fn user_of(c: &Connection, id: &str, key: i32) -> Result<Option<(String, Info)>> {
    let reply = c
        .call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "globalShortcutsByKey", &((vec![key, 0, 0, 0],), (0i32,)))
        .await
        .context("kglobalaccel globalShortcutsByKey")?;
    let users: Vec<Info> = reply.body().deserialize()?;
    Ok(users.into_iter().find(|u| !(u.2 == COMPONENT && u.0 == id)).map(|u| (format!("{}: {}", u.3, u.1), u)))
}

/// Who already uses `key` (e.g. "Session Management: Lock Session"), or None if it's free for `id`.
pub async fn conflict(id: &str, key: i32) -> Result<Option<String>> {
    if key == 0 {
        return Ok(None);
    }
    Ok(user_of(&conn().await?, id, key).await?.map(|(who, _)| who))
}

/// Bind `key` (0 = none) to shortcut `id`. A key another shortcut uses is taken from it when
/// `take_over` is set (like System Settings' "Reassign"), otherwise refused.
pub async fn set(id: &str, description: &str, key: i32, take_over: bool) -> Result<()> {
    let c = conn().await?;
    if key != 0
        && let Some((who, u)) = user_of(&c, id, key).await?
    {
        if !take_over {
            bail!("{} is already used by {who}", key_text(key));
        }
        let rest: Vec<(Vec<i32>,)> = u.6.iter().filter(|k| **k != 0 && **k != key).map(|k| (vec![*k, 0, 0, 0],)).collect();
        let other = vec![u.2.clone(), u.0.clone(), u.3.clone(), u.1.clone()];
        c.call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "setForeignShortcutKeys", &(other, rest))
            .await
            .context("kglobalaccel: taking the key from its old shortcut")?;
        log::info!("took {} from {who}", key_text(key));
    }
    let keys: Vec<(Vec<i32>,)> = if key == 0 { vec![] } else { vec![(vec![key, 0, 0, 0],)] };
    c.call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "setForeignShortcutKeys", &(action_id(id, description), keys))
        .await
        .context("kglobalaccel setForeignShortcutKeys")?;
    Ok(())
}

/// Remove a shortcut the app no longer registers, so it leaves System Settings too.
pub async fn forget(id: &str) -> Result<()> {
    conn()
        .await?
        .call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "unregister", &(COMPONENT, id))
        .await?;
    Ok(())
}

/// Pause all global shortcuts while the user presses a new key combination in the settings
/// window, so pressing it there doesn't also trigger whatever it's bound to.
pub async fn block(on: bool) -> Result<()> {
    conn()
        .await?
        .call_method(Some(SERVICE), "/kglobalaccel", Some(IFACE), "blockGlobalShortcuts", &(on,))
        .await?;
    Ok(())
}

/// The keys are recorded right in the settings window.
pub fn bind_help() -> BindHelp {
    BindHelp {
        text: "Click a shortcut and press the keys you want (Esc cancels, Backspace clears). Save applies them; they're the same shortcuts as in System Settings.".into(),
        snippet: String::new(),
        desktop_editor: false,
    }
}
