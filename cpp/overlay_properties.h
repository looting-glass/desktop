#pragma once

#include <functional>
#include <initializer_list>

class QScreen;
class QString;
class QWindow;

// What the overlay window's QML properties (qml/Main.qml) ask for, and when that changes: shared by
// both kinds of overlay window.

// The monitor called `name` (QScreen::name, like "DP-1"), or null when there's none.
QScreen *screenNamed(const QString &name);

// Calls `react` after any of the overlay's QML properties `names` changed, or the monitors did (one
// plugged in, unplugged or moved): once for the lot when several change together, as a drag moves
// the card and resizes it.
void followProperties(QWindow *w, std::initializer_list<const char *> names, std::function<void()> react);
