use crate::create::CreateLink;
use crate::link_card::LinkCard;
use yew::prelude::*;

#[component]
pub fn App() -> Html {
    let show_create = use_state(|| false);

    if *show_create {
        let on_back = {
            let show_create = show_create.clone();
            Callback::from(move |_| show_create.set(false))
        };
        html! { <CreateLink {on_back} /> }
    } else {
        let on_create = {
            let show_create = show_create.clone();
            Callback::from(move |_| show_create.set(true))
        };
        html! { <Dashboard {on_create} /> }
    }
}

#[derive(Properties, PartialEq)]
struct DashboardProps {
    on_create: Callback<MouseEvent>,
}

#[component]
fn Dashboard(props: &DashboardProps) -> Html {
    html! {
        <div class="min-h-screen lg:grid lg:grid-cols-[248px_1fr]">
            <aside class="sidebar hidden border-r border-slate-200 bg-white px-5 py-7 lg:flex lg:flex-col">
                <a class="brand flex items-center gap-3 px-2" href="#" aria-label="Shortly home">
                    <span class="brand-mark" aria-hidden="true">{"↗"}</span>
                    <span class="text-xl font-bold tracking-tight">{"shortly"}</span>
                </a>
                <nav class="mt-12 space-y-1" aria-label="Main navigation">
                    <a class="nav-link active" href="#links"><span aria-hidden="true">{"▤"}</span>{"Links"}</a>
                    <a class="nav-link" href="#analytics"><span aria-hidden="true">{"▥"}</span>{"Analytics"}</a>
                    <a class="nav-link" href="#settings"><span aria-hidden="true">{"⚙"}</span>{"Settings"}</a>
                </nav>
                <div class="mt-auto rounded-2xl bg-indigo-50 p-4">
                    <p class="text-sm font-semibold text-indigo-950">{"Need more links?"}</p>
                    <p class="mt-1 text-xs leading-5 text-indigo-800">{"Upgrade your workspace for unlimited short links."}</p>
                    <a class="mt-4 inline-flex text-sm font-semibold text-indigo-700" href="#upgrade">{"Explore plans "}<span class="ml-1" aria-hidden="true">{"→"}</span></a>
                </div>
                <div class="mt-6 flex items-center gap-3 border-t border-slate-100 pt-5">
                    <div class="avatar" aria-hidden="true">{"MG"}</div>
                    <div class="min-w-0"><p class="truncate text-sm font-semibold">{"Muhammad Garebaldhie"}</p><p class="text-xs text-slate-500">{"Free plan"}</p></div>
                    <button class="ml-auto text-slate-400" type="button" aria-label="Account menu">{"···"}</button>
                </div>
            </aside>

            <main class="mx-auto w-full max-w-7xl px-5 py-7 sm:px-8 lg:px-10 lg:py-10">
                <header class="lg:hidden">
                    <div class="flex items-center gap-3"><span class="brand-mark" aria-hidden="true">{"↗"}</span><span class="text-lg font-bold">{"shortly"}</span></div>
                </header>

                <section class="mt-10" id="links">
                    <div class="flex flex-col justify-between gap-5 sm:flex-row sm:items-end">
                        <div>
                            <h1 class="mt-2 text-3xl font-bold tracking-tight sm:text-4xl">{"Links"}</h1>
                            <p class="mt-2 text-slate-500">{"Create, organize, and track your short links."}</p>
                        </div>
                        <button class="inline-flex items-center justify-center gap-2 rounded-xl bg-indigo-600 px-5 py-3 text-sm font-semibold text-white shadow-sm transition hover:bg-indigo-700" type="button" onclick={props.on_create.clone()}>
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
                        <LinkCard slug="summer-sale" title="Summer sale" url="https://example.com/summer-collection" clicks="3,482" date="Oct 12, 2026" tag="Marketing" />
                        <LinkCard slug="product-launch" title="Product launch" url="https://example.com/blog/new-product-launch" clicks="2,156" date="Oct 10, 2026" tag="Product" />
                        <LinkCard slug="newsletter-oct" title="October newsletter" url="https://example.com/newsletter/october" clicks="1,893" date="Oct 08, 2026" tag="Email" />
                        <LinkCard slug="our-story" title="Our story" url="https://example.com/about/our-story" clicks="987" date="Oct 05, 2026" tag="Social" />
                    </div>
                    <div class="border-t border-slate-100 px-5 py-4 text-sm sm:px-6"><span class="text-slate-500">{"Showing 4 of 4 links"}</span></div>
                </section>
                <footer class="py-7 text-center text-xs text-slate-400">{"© 2026 Shortly · Muhammad Garebaldhie"}</footer>
            </main>
        </div>
    }
}
