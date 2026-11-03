use chrono::NaiveDateTime;
use yew::prelude::*;

use crate::constant::{BACKEND_URL, FRONTEND_BASE_URL};

#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub slug: AttrValue,
    pub title: AttrValue,
    pub url: AttrValue,
    pub clicks: AttrValue,
    pub date: AttrValue,
    pub tag: AttrValue,
}

#[component]
pub fn Card(props: &CardProps) -> Html {
    let formatted_date = NaiveDateTime::parse_from_str(props.date.as_str(), "%Y-%m-%dT%H:%M:%S%.f")
        .unwrap()
        .format("%A, %B %-d, %Y")
        .to_string();

    let redirect_url = format!("{}/{}", BACKEND_URL, props.slug.clone());

    html! {
        <a class="link-card" href={redirect_url}>
            <div class="flex items-start justify-between gap-4">
                <div class="min-w-0"><span class="short-link">{format!("{}/{}", FRONTEND_BASE_URL, props.slug.clone())}</span><span class="link-tag">{props.tag.clone()}</span></div>
                <span class="card-arrow" aria-hidden="true">{"↗"}</span>
            </div>
            <p class="card-title">{props.title.clone()}</p>
            <p class="card-destination">{props.url.clone()}</p>
            <div class="card-meta"><span><strong>{props.clicks.clone()}</strong>{" clicks"}</span><span>{formatted_date}</span></div>
        </a>
    }
}
