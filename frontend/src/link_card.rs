use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct LinkCardProps {
    pub slug: AttrValue,
    pub title: AttrValue,
    pub url: AttrValue,
    pub clicks: AttrValue,
    pub date: AttrValue,
    pub tag: AttrValue,
}

#[component]
pub fn LinkCard(props: &LinkCardProps) -> Html {
    html! {
        <a class="link-card" href={props.url.clone()}>
            <div class="flex items-start justify-between gap-4">
                <div class="min-w-0"><span class="short-link">{"shr.tly/"}{props.slug.clone()}</span><span class="link-tag">{props.tag.clone()}</span></div>
                <span class="card-arrow" aria-hidden="true">{"↗"}</span>
            </div>
            <p class="card-title">{props.title.clone()}</p>
            <p class="card-destination">{props.url.clone()}</p>
            <div class="card-meta"><span><strong>{props.clicks.clone()}</strong>{" clicks"}</span><span>{props.date.clone()}</span></div>
        </a>
    }
}
