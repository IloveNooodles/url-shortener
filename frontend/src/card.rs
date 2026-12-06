use chrono::NaiveDateTime;
use yew::prelude::*;

use crate::constant::FRONTEND_BASE_URL;

#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub slug: AttrValue,
    pub title: AttrValue,
    pub url: AttrValue,
    pub clicks: AttrValue,
    pub date: AttrValue,
}

fn strip_scheme(value: &str) -> &str {
    value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .unwrap_or(value)
}

#[component]
pub fn Card(props: &CardProps) -> Html {
    let date = NaiveDateTime::parse_from_str(props.date.as_str(), "%Y-%m-%dT%H:%M:%S%.f")
        .map(|d| d.format("%b %-d, %Y").to_string())
        .unwrap_or_else(|_| props.date.as_str().to_string());

    let title = if props.title.as_str().trim().is_empty() {
        "Untitled link".to_string()
    } else {
        props.title.as_str().to_string()
    };

    let href = format!("{}/{}", FRONTEND_BASE_URL, props.slug.as_str());
    let display = format!(
        "{}/{}",
        strip_scheme(FRONTEND_BASE_URL),
        props.slug.as_str()
    );

    html! {
        <a class="card" href={href} target="_blank" rel="noopener noreferrer">
            <div class="card-top">
                <span class="card-link">{ display }</span>
                <span class="card-arrow" aria-hidden="true">{"↗"}</span>
            </div>
            <p class="card-title">{ title }</p>
            <p class="card-url">{ props.url.clone() }</p>
            <span class="sr-only">{"Opens in a new tab"}</span>
            <div class="card-meta">
                <span><strong>{ props.clicks.clone() }</strong>{" clicks"}</span>
                <span>{ date }</span>
            </div>
        </a>
    }
}
