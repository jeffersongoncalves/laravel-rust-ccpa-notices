use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_ccpa::{
    CcpaField, CcpaServiceProvider, DataCategory, Field, ModelSpec, PiCategory,
};
use laravel_rust_ccpa_notices::{
    Activity, CcpaNoticesServiceProvider, Links, Locale, Recipient, collects_sensitive, export,
    notice_at_collection, opt_out_links, privacy_policy, register, sells_or_shares,
};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("CCPA_BUSINESS_NAME", "Acme & Co"),
            ("CCPA_TOLL_FREE_NUMBER", "1-800-555-0100"),
        ]))
        .with_providers(|providers| {
            providers.add(
                CcpaServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(
                            Field::new("email")
                                .pi_category(PiCategory::Identifiers)
                                .shared(),
                        )
                        .field(
                            Field::new("location")
                                .category(DataCategory::Sensitive)
                                .pi_category(PiCategory::Geolocation),
                        ),
                ),
            );
            providers.add(CcpaNoticesServiceProvider);
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn discloses_categories_purposes_and_links() {
    app()
        .scope(async || {
            register(Activity {
                name: "Orders".into(),
                purpose: "Deliver purchases".into(),
                models: vec!["Customer".into()],
                sources: vec!["Directly from you".into()],
                recipients: vec![Recipient {
                    name: "ShipFast".into(),
                    role: Some("service_provider".into()),
                }],
                retention: Some("7 years".into()),
                ..Activity::default()
            })
            .await?;

            let data = export().await?;
            assert_eq!(data["business"]["name"], "Acme & Co");
            assert_eq!(
                data["categories"],
                serde_json::json!(["geolocation", "identifiers"])
            );
            assert_eq!(data["sensitive"], serde_json::json!(["geolocation"]));
            assert_eq!(data["shared"], serde_json::json!(["identifiers"]));
            assert_eq!(data["sold"], serde_json::json!([]));
            assert_eq!(
                data["activities"][0]["personal_information"][1]["sensitive"],
                true
            );
            assert!(sells_or_shares() && collects_sensitive());

            let links = Links {
                requests: Some("/privacy/requests"),
                opt_out: Some("/do-not-sell"),
                limit: Some("/limit"),
                policy: Some("/privacy"),
            };
            let html = privacy_policy(Locale::En, links).await?;
            assert!(html.contains("Acme &amp; Co collects"));
            assert!(html.contains("Geolocation data, Identifiers"));
            assert!(html.contains("ShipFast (service provider)"));
            assert!(html.contains("for cross-context behavioral advertising: Identifiers"));
            assert!(html.contains("1-800-555-0100"));
            assert!(html.contains("href=\"/do-not-sell\""));

            let es = notice_at_collection(Locale::Es, links).await?;
            assert!(es.contains("Datos de geolocalización, Identificadores"));
            assert!(es.contains("Deliver purchases"));
            assert!(es.contains("Limitar el uso"));

            assert_eq!(opt_out_links(Locale::En, Links::default()), "");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
