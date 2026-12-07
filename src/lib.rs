//! CCPA/CPRA notices for Laravel for Rust: register each business or commercial purpose with the
//! `laravel-rust-ccpa` models it uses, and get everything the privacy policy must disclose (Cal.
//! Civ. Code §1798.130(a)(5); CCPA Regulations §7011): the categories collected, sensitive, sold
//! and shared, per purpose with sources, recipients and retention. [`privacy_policy`],
//! [`notice_at_collection`] and [`opt_out_links`] render them in English or Spanish; `ccpa:notices`
//! prints them and warns which links you must post.

mod policy;

use std::collections::{BTreeMap, BTreeSet};

use laravel::config::{Config, Env};
use laravel::console::clap;
use laravel::container::Registrar;
use laravel::db::Json;
use laravel::foundation::ServiceProvider;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub use policy::{Links, Locale, notice_at_collection, opt_out_links, privacy_policy};

/// One business or commercial purpose for which you collect personal information.
#[model(table = "ccpa_processing_activities")]
pub struct ProcessingActivity {
    pub id: i64,
    pub name: String,
    /// Business or commercial purpose (§1798.140(e)).
    pub purpose: String,
    pub consumers: Option<Json<Vec<String>>>,
    pub data_categories: Option<Json<Vec<String>>>,
    pub models: Option<Json<Vec<String>>>,
    pub sources: Option<Json<Vec<String>>>,
    pub recipients: Option<Json<Vec<Recipient>>>,
    pub retention: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Who the information is disclosed to. `role`: `service_provider`, `contractor` or `third_party`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipient {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// A purpose to register.
#[derive(Debug, Clone, Default)]
pub struct Activity {
    pub name: String,
    pub purpose: String,
    /// Such as customers, job applicants, website visitors.
    pub consumers: Vec<String>,
    /// Free text, beside the declared columns of `models`.
    pub data_categories: Vec<String>,
    /// Privacy model names (`ModelSpec::new("Customer", ..)`): their declared columns join in.
    pub models: Vec<String>,
    /// Categories of sources: directly from you, your devices, service providers...
    pub sources: Vec<String>,
    pub recipients: Vec<Recipient>,
    /// How long, or the criteria used to decide (§1798.100(a)(3)).
    pub retention: Option<String>,
}

/// The business, as the privacy policy names it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Business {
    /// `CCPA_BUSINESS_NAME`, default `APP_NAME`.
    pub name: Option<String>,
    /// `CCPA_BUSINESS_CONTACT`.
    pub contact: Option<String>,
    /// `CCPA_TOLL_FREE_NUMBER`: at least two methods to submit requests, including a toll-free
    /// number unless you only operate online with a direct relationship (§1798.130(a)(1)).
    pub toll_free_number: Option<String>,
}

pub(crate) fn business() -> Business {
    laravel::config::config().section::<Business>().clone()
}

fn list<T: Clone>(value: Option<&Json<Vec<T>>>) -> Vec<T> {
    value.map(|json| json.0.clone()).unwrap_or_default()
}

/// Register a purpose.
///
/// # Errors
///
/// When the insert fails.
pub async fn register(activity: Activity) -> laravel::Result<ProcessingActivity> {
    create!(ProcessingActivity {
        name: activity.name,
        purpose: activity.purpose,
        consumers: Some(Json(activity.consumers)),
        data_categories: Some(Json(activity.data_categories)),
        models: Some(Json(activity.models)),
        sources: Some(Json(activity.sources)),
        recipients: Some(Json(activity.recipients)),
        retention: activity.retention,
    })
    .await
}

type Row = BTreeMap<String, String>;

fn yes(row: &Row, key: &str) -> bool {
    row.get(key).is_some_and(|value| value == "true")
}

/// The PI categories of `rows`, sorted, without duplicates.
fn categories<'a>(rows: impl Iterator<Item = &'a Row>) -> Vec<String> {
    rows.filter_map(|row| row.get("pi_category").filter(|c| !c.is_empty()))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Everything the privacy policy discloses: `business`, `categories`, `sensitive`, `sold`,
/// `shared` (PI categories across every declared column) and `activities` (by name), each with its
/// declared columns.
///
/// # Errors
///
/// When the query fails.
pub async fn export() -> laravel::Result<Value> {
    let inventory = laravel_rust_ccpa::privacy::inventory();
    let activities = ProcessingActivity::query()
        .order_by(ProcessingActivity::name.asc())
        .get()
        .await?;
    let activities: Vec<Value> = activities
        .iter()
        .map(|activity| {
            let models = list(activity.models.as_ref());
            let rows: Vec<&Row> = models
                .iter()
                .flat_map(|model| {
                    inventory
                        .iter()
                        .filter(move |row| row.get("model") == Some(model))
                })
                .collect();
            let columns: Vec<Value> = rows
                .iter()
                .map(|row| {
                    json!({
                        "table": row.get("table"),
                        "column": row.get("column"),
                        "pi_category": row.get("pi_category"),
                        "sensitive": row.get("category").map(String::as_str) == Some("sensitive"),
                        "sold": yes(row, "sold"),
                        "shared": yes(row, "shared"),
                        "retention": row.get("retention").filter(|r| !r.is_empty()),
                    })
                })
                .collect();
            json!({
                "name": activity.name,
                "purpose": activity.purpose,
                "consumers": list(activity.consumers.as_ref()),
                "categories": categories(rows.iter().copied()),
                "data_categories": list(activity.data_categories.as_ref()),
                "personal_information": columns,
                "sources": list(activity.sources.as_ref()),
                "recipients": list(activity.recipients.as_ref()),
                "retention": activity.retention,
            })
        })
        .collect();
    Ok(json!({
        "business": business(),
        "categories": categories(inventory.iter()),
        "sensitive": categories(inventory.iter().filter(|row| row.get("category").map(String::as_str) == Some("sensitive"))),
        "sold": categories(inventory.iter().filter(|row| yes(row, "sold"))),
        "shared": categories(inventory.iter().filter(|row| yes(row, "shared"))),
        "activities": activities,
    }))
}

/// You must post a "Limit the Use of My Sensitive Personal Information" link when you collect
/// any (§1798.135(a)(2)).
#[must_use]
pub fn collects_sensitive() -> bool {
    laravel_rust_ccpa::privacy::inventory()
        .iter()
        .any(|row| row.get("category").map(String::as_str) == Some("sensitive"))
}

/// You must post a "Do Not Sell or Share My Personal Information" link when you sell or share
/// any (§1798.135(a)(1)).
#[must_use]
pub fn sells_or_shares() -> bool {
    laravel_rust_ccpa::privacy::inventory()
        .iter()
        .any(|row| yes(row, "sold") || yes(row, "shared"))
}

fn joined(values: &Value) -> String {
    let text = values
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if text.is_empty() { "none".into() } else { text }
}

/// `ccpa:notices [--json]`: what the privacy policy and notice at collection disclose.
#[derive(clap::Parser)]
#[command(
    name = "ccpa:notices",
    about = "Show what your CCPA privacy policy and notice at collection disclose"
)]
pub struct NoticesCommand {
    /// Print everything the privacy policy discloses, as JSON.
    #[arg(long)]
    json: bool,
}

#[laravel::console::command]
impl NoticesCommand {
    async fn handle(self) -> laravel::Result<()> {
        let data = export().await?;
        if self.json {
            println!("{data:#}");
            return Ok(());
        }
        println!("Activity | Purpose | Categories | Recipients | Retention");
        for activity in data["activities"].as_array().into_iter().flatten() {
            let mut categories: Vec<&str> = Vec::new();
            for key in ["categories", "data_categories"] {
                categories.extend(
                    activity[key]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                );
            }
            let recipients: Vec<&str> = activity["recipients"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| r["name"].as_str())
                .collect();
            let dash = |text: String| if text.is_empty() { "-".into() } else { text };
            println!(
                "{} | {} | {} | {} | {}",
                activity["name"].as_str().unwrap_or_default(),
                activity["purpose"].as_str().unwrap_or_default(),
                dash(categories.join(", ")),
                dash(recipients.join(", ")),
                activity["retention"].as_str().unwrap_or("-"),
            );
        }
        println!(
            "Sold: {}. Shared: {}. Sensitive: {}.",
            joined(&data["sold"]),
            joined(&data["shared"]),
            joined(&data["sensitive"])
        );
        if sells_or_shares() {
            println!(
                "You sell or share personal information: post a \"Do Not Sell or Share My Personal Information\" link."
            );
        }
        if collects_sensitive() {
            println!(
                "You collect sensitive personal information: post a \"Limit the Use of My Sensitive Personal Information\" link, unless you only use it for the purposes of Regulations §7027(m)."
            );
        }
        Ok(())
    }
}

/// Registers the `ccpa_processing_activities` migration and `ccpa:notices`.
pub struct CcpaNoticesServiceProvider;

impl ServiceProvider for CcpaNoticesServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let get = |name: &str| env.get::<String>(name).filter(|value| !value.is_empty());
        config.set(Business {
            name: get("CCPA_BUSINESS_NAME").or_else(|| get("APP_NAME")),
            contact: get("CCPA_BUSINESS_CONTACT"),
            toll_free_number: get("CCPA_TOLL_FREE_NUMBER"),
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.commands().add::<NoticesCommand>();
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
