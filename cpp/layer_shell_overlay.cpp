#include "layer_shell_overlay.h"

#include "overlay_properties.h"

#include <LayerShellQt/Window>
#include <QRegion>
#include <QScreen>
#include <QWindow>

void makeLayerShellOverlay(QWindow *w)
{
    if (w->handle())
        w->destroy();
    auto *ls = LayerShellQt::Window::get(w);
    ls->setScope(QStringLiteral("lootingglass-overlay"));
    ls->setLayer(LayerShellQt::Window::LayerOverlay);
    ls->setKeyboardInteractivity(LayerShellQt::Window::KeyboardInteractivityOnDemand);
    ls->setActivateOnShow(true);
    // The surface covers its whole monitor (over panels) and is transparent. QML draws the
    // overlay's card where its margins put it, and the input region is the card, so clicks
    // beside it reach the game. Moving or resizing the overlay then only redraws the card:
    // moving the surface itself would need the compositor, which applies it a frame or more
    // after the pointer events that asked for it, so a drag would fight its own moves.
    using LayerShellQt::Window;
    ls->setAnchors(Window::Anchors(Window::AnchorTop | Window::AnchorBottom | Window::AnchorLeft
                                   | Window::AnchorRight));
    ls->setExclusiveZone(-1);
    w->setProperty("coversMonitor", true);
    // The monitor, input region and keyboard come from QML properties, applied on every show:
    // the surface is recreated on every show, so its monitor is chosen each time.
    auto apply = [w, ls] {
        if (QScreen *s = screenNamed(w->property("overlayScreen").toString())) {
            if (ls->screen() != s)
                ls->setScreen(s);
        } else if (!ls->wantsToBeOnActiveScreen()) {
            // The active screen: the game's when the hotkey is pressed.
            ls->setWantsToBeOnActiveScreen(true);
        }
        const QRegion card(w->property("cardRect").toRect());
        if (w->mask() != card)
            w->setMask(card);
        // Off while the game copies an item, so Ctrl+C reaches the game with the overlay still
        // on screen.
        const auto keyboard = w->property("wantsKeyboard").toBool() ? Window::KeyboardInteractivityOnDemand
                                                                     : Window::KeyboardInteractivityNone;
        if (ls->keyboardInteractivity() != keyboard)
            ls->setKeyboardInteractivity(keyboard);
    };
    apply();
    QObject::connect(w, &QWindow::visibleChanged, w, apply);
    // Moves, resizes and monitor changes while it's shown.
    followProperties(w, {"overlayScreen", "cardRect", "wantsKeyboard"}, [w, ls, apply] {
        if (!w->isVisible())
            return;
        QScreen *screenBefore = ls->screen();
        apply();
        // A layer surface can't change monitors: moved to another one, show it again there.
        if (ls->screen() != screenBefore) {
            w->hide();
            w->show();
        }
    });
}
