use gloo_net::http::Request;
use serde::Deserialize;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::{Route, card::Card};

#[derive(Properties, PartialEq)]
pub struct DashboardProps {}

#[derive(Deserialize)]
pub struct Link {
    pub id: i32,
    pub short_url: String,
    pub long_url: String,
    pub click: i32,
    pub title: String,
    pub updated_at: String,
}

#[component]
pub fn Dashboard(props: &DashboardProps) -> Html {
    let link_state: UseStateHandle<Vec<Link>> = use_state(|| vec![]);
    let navigator = use_navigator().unwrap();
    let onclick = Callback::from(move |e| {
        navigator.push(&Route::Shorten);
    });

    let link_for_effect = link_state.clone();
    use_effect_with((), move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            let url = "/api/v1/shorten";
            let response = Request::get(url).send().await;

            if let Ok(res) = response {
                link_for_effect.set(res.json().await.unwrap_or_default());
            };
        })
    });

    html! {
        <div class="min-h-screen lg:grid lg:grid-cols-[248px_1fr]">
            <aside class="sidebar hidden border-r border-slate-200 bg-white px-5 py-7 lg:flex lg:flex-col">
                <a class="brand flex items-center gap-3 px-2" href="#" aria-label="Shortly home">
                    <span class="brand-mark" aria-hidden="true">{"↗"}</span>
                    <span class="text-xl font-bold tracking-tight">{"shortly"}</span>
                </a>
            </aside>

            <main class="mx-auto w-full max-w-7xl px-5 py-7 sm:px-8 lg:px-10 lg:py-10">
                <header class="lg:hidden">
                    <div class="flex items-center gap-3"><span class="brand-mark" aria-hidden="true">{"↗"}</span><span class="text-lg font-bold">{"shortly"}</span></div>
                </header>

                <section class="mt-10" id="links">
                    <div class="flex flex-col justify-between gap-5 sm:flex-row sm:items-end">
                        <div>
                            <h1 class="mt-2 text-3xl font-bold tracking-tight sm:text-4xl">{"Links"}</h1>
                            <p class="mt-1 text-slate-500">{"Create, organize, and track your short links."}</p>
                        </div>
                        <button class="inline-flex items-center justify-center gap-2 rounded-xl bg-indigo-600 px-5 py-3 text-sm font-semibold text-white shadow-sm transition hover:bg-indigo-700" type="button" {onclick}>
                            <span class="text-lg leading-none" aria-hidden="true">{"+"}</span>{"Create link"}
                        </button>
                    </div>
                </section>

                <section class="mt-8 overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-sm" aria-labelledby="recent-links-title">
                    <div class="border-b border-slate-100 px-5 py-5 sm:px-6">
                        <h2 class="text-base font-semibold" id="recent-links-title">{"Your links"}</h2>
                        <p class="mt-1 text-sm text-slate-500">{"Manage and monitor your shortened URLs."}</p>
                        <p class="mt-1 text-xs text-slate-400">{"Tags are placeholders for now."}</p>
                    </div>
                    <div class="link-grid" aria-live="polite">
                        {for link_state.iter().map(|link| html! {
                            <Card
                                key={link.id.to_string()}
                                slug={link.short_url.clone()}
                                title={link.title.clone()}
                                url={link.long_url.clone()}
                                clicks={link.click.to_string()}
                                date={link.updated_at.clone()}
                                tag="Shortener"
                            />
                        })}
                    </div>
                    <div class="border-t border-slate-100 px-5 py-4 text-sm sm:px-6"><span class="text-slate-500">{format!("Showing {} of {} links", link_state.len(), link_state.len())}</span></div>
                </section>
                <footer class="py-7 text-center text-xs text-slate-400">{"© 2026 Shortly · Muhammad Garebaldhie"}</footer>
            </main>
        </div>
    }
}
