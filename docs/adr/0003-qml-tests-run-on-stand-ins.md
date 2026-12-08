# QML tests run on QML stand-ins of the Rust objects

Qt Quick Tests (`tests/qml`, run by their own Qt Quick Test runner) load the components against QML
stand-ins of the Rust singletons (`tests/qml/imports/dev/lootingglass/`: `Backend.qml`,
`Market.qml`), because the cxx-qt types exist only inside the app binary. So the two halves are
tested apart: the decisions in Rust with `cargo test`, how QML handles clicks, focus, typing and
model changes with Qt Quick Tests on the stand-ins. The glue between them (bridge methods, model
adapters) stays thin enough to read at a glance, since neither suite runs it. A Rust list model
therefore gets a stand-in too: a QML `ListModel` with the same roles and methods, which the tests
drive the way the real model would (one row's `setProperty` for a `dataChanged`, `append`/`remove`,
`clear` for a reset). The app's plain C++ (the image providers in `cpp/`) has no Rust in it, so the
runner builds and registers the real ones.
