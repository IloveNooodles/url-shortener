use yew::prelude::*;

mod card;
mod create;
mod index;

#[component]
pub fn App() -> Html {
    let show_create = use_state(|| false);

    if *show_create {
        let on_back = {
            let show_create = show_create.clone();
            Callback::from(move |_| show_create.set(false))
        };
        html! { <create::CreateLink {on_back} /> }
    } else {
        let on_create = {
            let show_create = show_create.clone();
            Callback::from(move |_| show_create.set(true))
        };
        html! { <index::Dashboard {on_create} /> }
    }
}
fn main() {
    yew::Renderer::<App>::new().render();
}
