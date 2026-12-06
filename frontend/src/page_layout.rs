use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;

#[derive(Properties, PartialEq)]
pub struct PageLayoutProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn PageLayout(props: &PageLayoutProps) -> Html {
    html! {
        <div class="page-layout">
            <a class="skip-link" href="#main">{"Skip to content"}</a>
            <header class="topbar">
                <div class="topbar-inner">
                    <Link<Route> to={Route::Index} classes="brand">
                        <span class="brand-mark" aria-hidden="true">{"↗"}</span>
                        <span class="brand-name">{"shortly"}</span>
                    </Link<Route>>
                    <span class="topbar-note">{"A shorter way to share."}</span>
                </div>
            </header>
            <main id="main" class="main">
                { props.children.clone() }
            </main>
        </div>
    }
}
