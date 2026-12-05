//! The HTTP client every request goes out on, so they share its connection pool and TLS setup.
//! It has no timeout of its own: each request sets the one that suits what it fetches, from a
//! trade search to a release download.

use std::sync::LazyLock;

pub fn client() -> &'static reqwest::Client {
    static CLIENT: LazyLock<reqwest::Client> =
        LazyLock::new(|| reqwest::Client::builder().build().expect("http client"));
    &CLIENT
}
