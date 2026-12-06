use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

mod card;
mod constant;
mod create;
mod index;
mod model;
mod page_layout;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Index,
    #[at("/link/shorten")]
    Shorten,
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Index => html! { <index::Dashboard />},
        Route::Shorten => html! { <create::CreateLink />},
    }
}

#[component]
pub fn App() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}
fn main() {
    yew::Renderer::<App>::new().render();
}
