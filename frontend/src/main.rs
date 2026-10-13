mod create;
mod index;
mod link_card;

fn main() {
    yew::Renderer::<index::App>::new().render();
}
