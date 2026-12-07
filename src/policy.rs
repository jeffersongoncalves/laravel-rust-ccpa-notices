//! The privacy policy, notice at collection and opt-out links, rendered from [`export`].

use std::fmt::Write as _;

use serde_json::Value;

use crate::{ProcessingActivity, collects_sensitive, export, sells_or_shares};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Language of the notices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Es,
}

/// Where the links go; a link without a URL isn't shown.
#[derive(Debug, Clone, Copy, Default)]
pub struct Links<'a> {
    /// Where consumers submit requests to know, delete or correct.
    pub requests: Option<&'a str>,
    /// "Do Not Sell or Share My Personal Information".
    pub opt_out: Option<&'a str>,
    /// "Limit the Use of My Sensitive Personal Information".
    pub limit: Option<&'a str>,
    /// The privacy policy (for the notice at collection).
    pub policy: Option<&'a str>,
}

struct Text {
    title: &'static str,
    updated_at: &'static str,
    intro: &'static str,
    collected: &'static str,
    none: &'static str,
    sensitive: &'static str,
    processing: &'static str,
    purpose: &'static str,
    categories_label: &'static str,
    sources: &'static str,
    recipients: &'static str,
    retention: &'static str,
    sale_sharing: &'static str,
    no_sale: &'static str,
    sold: &'static str,
    shared: &'static str,
    minors: &'static str,
    rights: &'static str,
    rights_list: [&'static str; 5],
    no_discrimination: &'static str,
    agent: &'static str,
    how: &'static str,
    requests_link: &'static str,
    do_not_sell: &'static str,
    limit: &'static str,
    notice_title: &'static str,
    notice_collect: &'static str,
    notice_purposes: &'static str,
    notice_sold: &'static str,
    notice_policy: &'static str,
    /// PI categories and recipient roles.
    labels: [(&'static str, &'static str); 14],
}

const EN: Text = Text {
    title: "Privacy policy",
    updated_at: "Last updated on :date.",
    intro: "This policy explains how :name collects, uses, sells and shares your personal information, and the rights you have under the California Consumer Privacy Act.",
    collected: "Personal information we collected in the past 12 months",
    none: "None.",
    sensitive: "Sensitive personal information: :categories.",
    processing: "Why we collect it",
    purpose: "Business or commercial purpose",
    categories_label: "Categories",
    sources: "Where it comes from",
    recipients: "Who we disclose it to",
    retention: "How long we keep it",
    sale_sharing: "Sale and sharing",
    no_sale: "We do not sell or share your personal information.",
    sold: "In the past 12 months we sold these categories: :categories.",
    shared: "In the past 12 months we shared these categories for cross-context behavioral advertising: :categories.",
    minors: "We do not sell or share the personal information of consumers we know are under 16 without their (or, under 13, their parent's) opt-in consent.",
    rights: "Your rights",
    rights_list: [
        "Know what personal information we collect, use, disclose, sell and share, and get a copy of it",
        "Delete the personal information we collected from you",
        "Correct inaccurate personal information",
        "Opt out of the sale or sharing of your personal information",
        "Limit the use and disclosure of your sensitive personal information",
    ],
    no_discrimination: "We will not discriminate against you for exercising these rights.",
    agent: "You can use an authorized agent to make a request on your behalf. We will verify your identity before acting on a request to know, delete or correct.",
    how: "To make a request:",
    requests_link: "Submit a request",
    do_not_sell: "Do Not Sell or Share My Personal Information",
    limit: "Limit the Use of My Sensitive Personal Information",
    notice_title: "Notice at collection",
    notice_collect: "We collect these categories of personal information: :categories.",
    notice_purposes: "We use them for: :purposes.",
    notice_sold: "We sell or share some of this information. You can opt out at any time.",
    notice_policy: "Read our privacy policy, including how long we keep each category",
    labels: [
        ("identifiers", "Identifiers"),
        ("customer_records", "Customer records"),
        ("protected_classifications", "Protected classifications"),
        ("commercial", "Commercial information"),
        ("biometric", "Biometric information"),
        ("internet_activity", "Internet or network activity"),
        ("geolocation", "Geolocation data"),
        ("sensory", "Sensory data"),
        ("professional", "Professional or employment information"),
        ("education", "Education information"),
        ("inferences", "Inferences"),
        ("service_provider", "service provider"),
        ("contractor", "contractor"),
        ("third_party", "third party"),
    ],
};

const ES: Text = Text {
    title: "Política de privacidad",
    updated_at: "Última actualización: :date.",
    intro: "Esta política explica cómo :name recopila, usa, vende y comparte su información personal, y los derechos que usted tiene según la Ley de Privacidad del Consumidor de California.",
    collected: "Información personal que recopilamos en los últimos 12 meses",
    none: "Ninguna.",
    sensitive: "Información personal sensible: :categories.",
    processing: "Por qué la recopilamos",
    purpose: "Finalidad comercial o empresarial",
    categories_label: "Categorías",
    sources: "De dónde proviene",
    recipients: "A quién la divulgamos",
    retention: "Cuánto tiempo la conservamos",
    sale_sharing: "Venta y uso compartido",
    no_sale: "No vendemos ni compartimos su información personal.",
    sold: "En los últimos 12 meses vendimos estas categorías: :categories.",
    shared: "En los últimos 12 meses compartimos estas categorías para publicidad conductual entre contextos: :categories.",
    minors: "No vendemos ni compartimos la información personal de consumidores que sabemos menores de 16 años sin su consentimiento expreso (o, si son menores de 13, el de sus padres).",
    rights: "Sus derechos",
    rights_list: [
        "Saber qué información personal recopilamos, usamos, divulgamos, vendemos y compartimos, y obtener una copia",
        "Eliminar la información personal que recopilamos de usted",
        "Corregir información personal inexacta",
        "Excluirse de la venta o el uso compartido de su información personal",
        "Limitar el uso y la divulgación de su información personal sensible",
    ],
    no_discrimination: "No lo discriminaremos por ejercer estos derechos.",
    agent: "Puede usar un agente autorizado para presentar una solicitud en su nombre. Verificaremos su identidad antes de atender una solicitud de saber, eliminar o corregir.",
    how: "Para presentar una solicitud:",
    requests_link: "Enviar una solicitud",
    do_not_sell: "No vender ni compartir mi información personal",
    limit: "Limitar el uso de mi información personal sensible",
    notice_title: "Aviso en el momento de la recopilación",
    notice_collect: "Recopilamos estas categorías de información personal: :categories.",
    notice_purposes: "Las usamos para: :purposes.",
    notice_sold: "Vendemos o compartimos parte de esta información. Puede excluirse en cualquier momento.",
    notice_policy: "Lea nuestra política de privacidad, incluido cuánto tiempo conservamos cada categoría",
    labels: [
        ("identifiers", "Identificadores"),
        ("customer_records", "Registros de clientes"),
        ("protected_classifications", "Clasificaciones protegidas"),
        ("commercial", "Información comercial"),
        ("biometric", "Información biométrica"),
        ("internet_activity", "Actividad en internet o en la red"),
        ("geolocation", "Datos de geolocalización"),
        ("sensory", "Datos sensoriales"),
        ("professional", "Información profesional o laboral"),
        ("education", "Información educativa"),
        ("inferences", "Inferencias"),
        ("service_provider", "proveedor de servicios"),
        ("contractor", "contratista"),
        ("third_party", "tercero"),
    ],
};

fn text(locale: Locale) -> &'static Text {
    match locale {
        Locale::En => &EN,
        Locale::Es => &ES,
    }
}

impl Text {
    fn label<'a>(&self, key: &'a str) -> &'a str {
        self.labels
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(key, |(_, label)| label)
    }

    fn labels_of(&self, list: &Value) -> String {
        strings(list)
            .map(|key| self.label(key))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn strings(list: &Value) -> impl Iterator<Item = &str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn is_empty(list: &Value) -> bool {
    list.as_array().is_none_or(Vec::is_empty)
}

fn link(out: &mut String, url: &str, label: &str) {
    let _ = write!(out, "<a href=\"{}\">{}</a>", escape(url), escape(label));
}

fn entry(out: &mut String, term: &str, value: &str) {
    let _ = write!(out, "<dt>{}</dt><dd>{}</dd>", escape(term), escape(value));
}

/// The opt-out links you must post: "Do Not Sell or Share" when you sell or share, "Limit the
/// Use" when you collect sensitive personal information (§1798.135(a)). Empty when none applies.
#[must_use]
pub fn opt_out_links(locale: Locale, links: Links<'_>) -> String {
    let t = text(locale);
    let mut inner = String::new();
    if let Some(url) = links.opt_out.filter(|_| sells_or_shares()) {
        link(&mut inner, url, t.do_not_sell);
    }
    if let Some(url) = links.limit.filter(|_| collects_sensitive()) {
        link(&mut inner, url, t.limit);
    }
    if inner.is_empty() {
        return inner;
    }
    format!("<nav class=\"ccpa-opt-out-links\">{inner}</nav>")
}

/// The privacy policy (§1798.130(a)(5); Regulations §7011) as an HTML
/// `<article class="ccpa-privacy-policy">`: categories collected and sensitive, each purpose,
/// sale and sharing, the consumer rights, how to make a request and the opt-out links.
///
/// # Errors
///
/// When the query fails.
pub async fn privacy_policy(locale: Locale, links: Links<'_>) -> laravel::Result<String> {
    let t = text(locale);
    let data = export().await?;
    let updated_at = ProcessingActivity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.updated_at)
        .max();

    let mut out = String::from("<article class=\"ccpa-privacy-policy\">");
    let _ = write!(out, "<h2>{}</h2>", escape(t.title));
    if let Some(at) = updated_at {
        let date = at.strftime("%m/%d/%Y").to_string();
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.updated_at.replace(":date", &date))
        );
    }
    if let Some(name) = data["business"]["name"].as_str() {
        let _ = write!(out, "<p>{}</p>", escape(&t.intro.replace(":name", name)));
    }

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.collected));
    let collected = if is_empty(&data["categories"]) {
        t.none.to_owned()
    } else {
        t.labels_of(&data["categories"])
    };
    let _ = write!(out, "<p>{}</p>", escape(&collected));
    if !is_empty(&data["sensitive"]) {
        let line = t
            .sensitive
            .replace(":categories", &t.labels_of(&data["sensitive"]));
        let _ = write!(out, "<p>{}</p>", escape(&line));
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.processing));
    for activity in data["activities"].as_array().into_iter().flatten() {
        let _ = write!(
            out,
            "<section><h4>{}</h4><dl>",
            escape(activity["name"].as_str().unwrap_or_default())
        );
        entry(
            &mut out,
            t.purpose,
            activity["purpose"].as_str().unwrap_or_default(),
        );
        let categories: Vec<&str> = strings(&activity["categories"])
            .map(|key| t.label(key))
            .chain(strings(&activity["data_categories"]))
            .collect();
        if !categories.is_empty() {
            entry(&mut out, t.categories_label, &categories.join(", "));
        }
        if !is_empty(&activity["sources"]) {
            entry(
                &mut out,
                t.sources,
                &strings(&activity["sources"]).collect::<Vec<_>>().join(", "),
            );
        }
        if !is_empty(&activity["recipients"]) {
            let recipients: Vec<String> = activity["recipients"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| {
                    let name = r["name"].as_str().unwrap_or_default();
                    match r["role"].as_str() {
                        Some(role) => format!("{name} ({})", t.label(role)),
                        None => name.to_owned(),
                    }
                })
                .collect();
            entry(&mut out, t.recipients, &recipients.join(", "));
        }
        if let Some(retention) = activity["retention"].as_str().filter(|r| !r.is_empty()) {
            entry(&mut out, t.retention, retention);
        }
        out.push_str("</dl></section>");
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.sale_sharing));
    if is_empty(&data["sold"]) && is_empty(&data["shared"]) {
        let _ = write!(out, "<p>{}</p>", escape(t.no_sale));
    } else {
        for (key, line) in [("sold", t.sold), ("shared", t.shared)] {
            if !is_empty(&data[key]) {
                let line = line.replace(":categories", &t.labels_of(&data[key]));
                let _ = write!(out, "<p>{}</p>", escape(&line));
            }
        }
        let _ = write!(out, "<p>{}</p>", escape(t.minors));
    }
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3><ul>", escape(t.rights));
    for right in t.rights_list {
        let _ = write!(out, "<li>{}</li>", escape(right));
    }
    let _ = write!(
        out,
        "</ul><p>{}</p><p>{}</p><p>{}",
        escape(t.no_discrimination),
        escape(t.agent),
        escape(t.how)
    );
    if let Some(url) = links.requests {
        out.push(' ');
        link(&mut out, url, t.requests_link);
    }
    for key in ["toll_free_number", "contact"] {
        if let Some(value) = data["business"][key].as_str() {
            let _ = write!(out, " &middot; {}", escape(value));
        }
    }
    out.push_str("</p>");
    out.push_str(&opt_out_links(locale, links));
    out.push_str("</section></article>");
    Ok(out)
}

/// The notice at collection (Regulations §7012) as an HTML `<aside class="ccpa-notice-at-collection">`:
/// the categories collected, the purposes, whether you sell or share, the policy link and the
/// opt-out links.
///
/// # Errors
///
/// When the query fails.
pub async fn notice_at_collection(locale: Locale, links: Links<'_>) -> laravel::Result<String> {
    let t = text(locale);
    let data = export().await?;
    let dash = |text: String| if text.is_empty() { "-".into() } else { text };
    let mut purposes: Vec<&str> = Vec::new();
    for activity in data["activities"].as_array().into_iter().flatten() {
        if let Some(purpose) = activity["purpose"].as_str()
            && !purposes.contains(&purpose)
        {
            purposes.push(purpose);
        }
    }

    let mut out = String::from("<aside class=\"ccpa-notice-at-collection\">");
    let _ = write!(out, "<strong>{}</strong>", escape(t.notice_title));
    let collect = t
        .notice_collect
        .replace(":categories", &dash(t.labels_of(&data["categories"])));
    let uses = t
        .notice_purposes
        .replace(":purposes", &dash(purposes.join("; ")));
    let sale = if is_empty(&data["sold"]) && is_empty(&data["shared"]) {
        t.no_sale
    } else {
        t.notice_sold
    };
    for line in [collect.as_str(), uses.as_str(), sale] {
        let _ = write!(out, "<p>{}</p>", escape(line));
    }
    if let Some(url) = links.policy {
        out.push_str("<p>");
        link(&mut out, url, t.notice_policy);
        out.push_str("</p>");
    }
    out.push_str(&opt_out_links(locale, links));
    out.push_str("</aside>");
    Ok(out)
}
