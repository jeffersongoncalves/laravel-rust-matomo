//! Matomo tracking code for Laravel for Rust, configured from the database.
//!
//! [`MatomoSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `matomo` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `matomo` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatomoSettings {
    /// Comma-separated `setDomains` list (`*.example.com, example.org`). Empty = not set.
    pub domains: String,
    pub site_id: String,
    /// Tracker endpoint, relative to the host.
    pub file: String,
    /// Tracker script, relative to the host.
    pub script: String,
    /// Matomo host without scheme (`analytics.example.com`). Empty = no script.
    pub host_analytics: String,
}

impl Default for MatomoSettings {
    fn default() -> Self {
        Self {
            domains: String::new(),
            site_id: "1".into(),
            file: "matomo.php".into(),
            script: "matomo.js".into(),
            host_analytics: String::new(),
        }
    }
}

impl Settings for MatomoSettings {
    const GROUP: &'static str = "matomo";
}

/// The Matomo tracking code, or `""` without a host.
#[must_use]
pub fn script(settings: &MatomoSettings, nonce: Option<&str>) -> String {
    if settings.host_analytics.is_empty() {
        return String::new();
    }
    let domains: Vec<&str> = settings
        .domains
        .split(',')
        .map(str::trim)
        .filter(|domain| !domain.is_empty())
        .collect();
    let set_domains = if settings.domains.is_empty() {
        String::new()
    } else {
        format!("\n    _paq.push(['setDomains', {}]);", js(&domains))
    };
    format!(
        r#"<!-- Matomo -->
<script{}>
    var _paq = window._paq = window._paq || [];
    /* tracker methods like "setCustomDimension" should be called before "trackPageView" */{set_domains}
    _paq.push(['trackPageView']);
    _paq.push(['enableLinkTracking']);
    (function() {{
        var u="//{}/";
        _paq.push(['setTrackerUrl', u+'{}']);
        _paq.push(['setSiteId', '{}']);
        var d=document, g=d.createElement('script'), s=d.getElementsByTagName('script')[0];
        g.async=true; g.src=u+'{}'; s.parentNode.insertBefore(g,s);
    }})();
</script>
<!-- End Matomo Code -->"#,
        nonce_attribute(nonce),
        e(&settings.host_analytics),
        e(&settings.file),
        e(&settings.site_id),
        e(&settings.script)
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<MatomoSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
