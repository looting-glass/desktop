//! The HTTP client every request goes out on, so they share its connection pool and TLS setup,
//! and every request says who's asking (`get`, `post`). The client has no timeout of its own: each
//! request sets the one that suits what it fetches, from a trade search to a release download.

use reqwest::{IntoUrl, RequestBuilder, header::USER_AGENT};
use std::sync::LazyLock;

fn client() -> &'static reqwest::Client {
    static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
        // reqwest's TLS takes the process's default crypto provider (Cargo.toml says why ring).
        rustls::crypto::ring::default_provider().install_default().expect("only the HTTP client installs a TLS provider");
        reqwest::Client::builder().build().expect("http client")
    });
    &CLIENT
}

/// A GET request for `url` that says who's asking: `user_agent` is `Config::user_agent()`, which
/// GGG asks every client to send.
pub fn get(url: impl IntoUrl, user_agent: &str) -> RequestBuilder {
    client().get(url).header(USER_AGENT, user_agent)
}

/// A POST request for `url`, saying who's asking as `get` does.
pub fn post(url: impl IntoUrl, user_agent: &str) -> RequestBuilder {
    client().post(url).header(USER_AGENT, user_agent)
}

/// Send `request`, built by `get` or `post`.
pub async fn execute(request: reqwest::Request) -> reqwest::Result<reqwest::Response> {
    client().execute(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_request_says_whos_asking() {
        let agent = "LootingGlass/0.12.0 (contact: someone)";
        for request in [get("https://www.pathofexile.com/api/trade/data/stats", agent), post("https://poe.ninja/", agent)] {
            assert_eq!(request.build().unwrap().headers()[USER_AGENT], agent);
        }
    }
}
