use laravel_rust_matomo::{MatomoSettings, script};

#[test]
fn renders_the_tracking_code() {
    let settings = MatomoSettings {
        host_analytics: "stats.example.com".into(),
        domains: " *.example.com, ,example.org ".into(),
        site_id: "7".into(),
        ..MatomoSettings::default()
    };
    let html = script(&settings, Some("n"));
    assert!(html.contains(r#"<script nonce="n">"#));
    assert!(html.contains(r#"_paq.push(['setDomains', ["*.example.com","example.org"]]);"#));
    assert!(html.contains(r#"var u="//stats.example.com/";"#));
    assert!(html.contains("u+'matomo.php'") && html.contains("u+'matomo.js'"));
    assert!(html.contains("_paq.push(['setSiteId', '7']);"));
}

#[test]
fn skips_domains_when_empty_and_everything_without_a_host() {
    assert_eq!(script(&MatomoSettings::default(), None), "");
    let html = script(
        &MatomoSettings {
            host_analytics: "stats.example.com".into(),
            ..MatomoSettings::default()
        },
        None,
    );
    assert!(!html.contains("setDomains"));
}
