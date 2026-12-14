#pragma once

class QWindow;

// Makes the overlay a frameless always-on-top tool window the size of the card, on the monitor
// it was moved to or else the one under the cursor (the game's), where QML puts it.
void makeToolWindowOverlay(QWindow *w);
