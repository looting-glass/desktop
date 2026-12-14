#pragma once

class QWindow;

// The overlay's window: a layer-shell surface where Qt talks to a Wayland compositor, otherwise a
// tool window. Layer shell is a Wayland protocol, so off screen (QT_QPA_PLATFORM=offscreen for
// snapshots and measuring) or on X11 (LOOTINGGLASS_ALLOW_X11) there's no compositor to make the
// surface cover its monitor: the window would stay 1×1 pixels, with no room for the card.
void makeOverlay(QWindow *w);
