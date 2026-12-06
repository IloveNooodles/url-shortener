use gloo_net::http::Request;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::{Route, card::Card, model::Link as ShortLink, page_layout::PageLayout};

#[component]
pub fn Dashboard() -> Html {
    let link_state = use_state(|| None::<Vec<ShortLink>>);
    let link_for_effect = link_state.clone();

    use_effect_with((), move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(res) = Request::get("/api/v1/shorten").send().await {
                link_for_effect.set(Some(res.json().await.unwrap_or_default()));
            }
        });
    });

    let body = match (*link_state).as_ref() {
        None => html! {
            <div class="empty">
                <span class="empty-mark" aria-hidden="true">{"…"}</span>
                <p class="empty-title">{"Loading links"}</p>
                <p class="empty-text">{"Fetching your short links."}</p>
            </div>
        },
        Some(links) if links.is_empty() => html! {
            <div class="empty">
                <span class="empty-mark" aria-hidden="true">{"↗"}</span>
                <p class="empty-title">{"No links yet"}</p>
                <p class="empty-text">{"Create your first short link and it will show up here."}</p>
                <Link<Route> to={Route::Shorten} classes="btn btn-primary">{"Create link"}</Link<Route>>
            </div>
        },
        Some(links) => html! {
            <div class="link-grid" aria-live="polite">
                {for links.iter().map(|link| html! {
                    <Card
                        key={link.id.to_string()}
                        slug={link.short_url.clone()}
                        title={link.title.clone()}
                        url={link.long_url.clone()}
                        clicks={link.click.to_string()}
                        date={link.updated_at.clone()}
                    />
                })}
            </div>
        },
    };

    let meta = match (*link_state).as_ref() {
        Some(links) => {
            let links_count = links.len();
            let click_count: i32 = links.iter().map(|link| link.click).sum();
            format!(
                "{} {} · {} {}",
                links_count,
                if links_count == 1 { "link" } else { "links" },
                click_count,
                if click_count == 1 { "click" } else { "clicks" }
            )
        }
        None => "Loading…".to_string(),
    };

    html! {
        <PageLayout>
            <header class="page-head enter">
                <div>
                    <p class="eyebrow">{"Your workspace"}</p>
                    <h1>{"Your links"}</h1>
                    <p class="sub">{"Shorten a URL. Share it anywhere. See who clicks."}</p>
                </div>
                <Link<Route> to={Route::Shorten} classes="btn btn-primary">
                    <span class="arrow" aria-hidden="true">{"+"}</span>{"Create link"}
                </Link<Route>>
            </header>

            <section class="panel enter enter-2" aria-labelledby="links-title">
                <div class="panel-head">
                    <div>
                        <h2 class="panel-title" id="links-title">{"All links"}</h2>
                        <p class="panel-meta">{ meta }</p>
                    </div>
                </div>
                { body }
            </section>

            <footer class="foot">{"© 2026 Shortly · Muhammad Garebaldhie"}</footer>
        </PageLayout>
    }
}
