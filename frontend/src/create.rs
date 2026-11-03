use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use web_sys::{HtmlInputElement, Url};
use yew::prelude::*;
use yew_router::hooks::use_navigator;

use crate::{Route, constant::BACKEND_URL, model::Link};

#[derive(Properties, PartialEq)]
pub struct CreateLinkProps {}

#[derive(Serialize, Deserialize)]
struct CreateLinkRequest {
    long_url: String,
    short_url: Option<String>,
    title: String,
}

#[derive(Serialize, Deserialize)]
struct ErrorResponse {
    error: String,
}

#[component]
pub fn CreateLink(props: &CreateLinkProps) -> Html {
    let response_state = use_state(|| None::<Link>);
    let error_message = use_state(|| None::<String>);

    let long_url_ref = use_node_ref();
    let short_url_ref = use_node_ref();
    let title_ref = use_node_ref();

    let navigator = use_navigator().unwrap();
    let submit_navigator = navigator.clone();
    let onclick = Callback::from(move |_| {
        navigator.push(&Route::Index);
    });

    let submit_error_message = error_message.clone();
    let submit_long_url_ref = long_url_ref.clone();
    let submit_short_url_ref = short_url_ref.clone();
    let submit_title_ref = title_ref.clone();

    let submit_link = Callback::from(move |event: SubmitEvent| {
        event.prevent_default();

        let response_state = response_state.clone();
        let submit_error_message = submit_error_message.clone();
        let submit_navigator = submit_navigator.clone();

        let long_url = submit_long_url_ref
            .cast::<HtmlInputElement>()
            .map(|input| input.value())
            .unwrap_or_default();

        let short_url = submit_short_url_ref
            .cast::<HtmlInputElement>()
            .map(|input| input.value())
            .unwrap_or_default();

        let title = submit_title_ref
            .cast::<HtmlInputElement>()
            .map(|input| input.value())
            .unwrap_or_default();

        let payload = CreateLinkRequest {
            long_url,
            short_url: (!short_url.trim().is_empty()).then_some(short_url),
            title,
        };

        wasm_bindgen_futures::spawn_local(async move {
            let url = "/api/v1/shorten";
            let request = Request::post(url).json(&payload);
            match request {
                Ok(req) => match req.send().await {
                    Ok(response) if response.ok() => {
                        if let Ok(data) = response.json::<Link>().await {
                            response_state.set(Some(data));
                            submit_navigator.push(&Route::Index);
                        }
                    }
                    Ok(response) => {
                        let status = response.status();
                        let message = response
                            .json::<ErrorResponse>()
                            .await
                            .map(|body| body.error)
                            .unwrap_or_else(|_| format!("request failed {status}"));

                        submit_error_message.set(Some(message));
                    }
                    Err(e) => {
                        web_sys::console::error_1(&e.to_string().into());
                        submit_error_message.set(Some(e.to_string()));
                    }
                },
                Err(e) => {
                    web_sys::console::error_1(&e.to_string().into());
                    submit_error_message.set(Some(e.to_string()));
                }
            }
        });
    });

    let domain = match Url::new(BACKEND_URL) {
        Ok(res) => res.hostname(),
        Err(e) => BACKEND_URL.to_owned(),
    };

    html! {
        <main class="mx-auto max-w-3xl px-5 py-7 sm:px-8 lg:py-10">
            <header class="flex items-center justify-between">
                <button class="brand flex items-center gap-3 cursor-pointer" type="button" aria-label="Back to links" onclick={onclick.clone()}>
                    <span class="brand-mark" aria-hidden="true">{"↗"}</span>
                    <span class="text-xl font-bold tracking-tight">{"shortly"}</span>
                </button>
                <button class="text-sm font-medium text-slate-500 hover:text-slate-900 cursor-pointer" type="button" onclick={onclick.clone()} >
                    {"← Back to links"}
                </button>
            </header>
            <section class="mt-12">
                <p class="text-sm font-semibold text-indigo-600">{"LINK MANAGEMENT"}</p>
                <h1 class="mt-2 text-3xl font-bold tracking-tight">{"Create a short link"}</h1>
                <p class="mt-2 text-slate-500">{"Give your long URL a clean, memorable address."}</p>
                <form class="mt-8 rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8" onsubmit={submit_link}>
                    <label class="form-label" for="destination-url">{"Destination URL"}</label>
                    <input ref={long_url_ref} class="form-input" id="destination-url" name="url" type="url" placeholder="https://example.com/your-long-link" required={true} />
                    <p class="form-help">{"Paste the full address, including https://"}</p>

                    <label class="form-label mt-7" for="custom-slug">{"Custom short link "}<span class="font-normal text-slate-400">{"(optional)"}</span></label>
                    <div class="slug-input"><span>{format!("{}/", domain)}</span>
                        <input ref={short_url_ref} id="custom-slug" name="slug" type="text" placeholder="my-link" maxlength="40" pattern="[A-Za-z0-9_-]+" aria-describedby="slug-help" />
                    </div>
                    <p class="form-help" id="slug-help">{"Use letters, numbers, hyphens, or underscores."}</p>

                    <label class="form-label mt-7" for="link-title">{"Link name "}<span class="font-normal text-slate-400">{"(optional)"}</span></label>
                    <input ref={title_ref} class="form-input" id="link-title" name="title" type="text" placeholder="e.g. Summer campaign" maxlength="80" />
                    <div class="mt-8 flex flex-col-reverse gap-3 border-t border-slate-100 pt-6 sm:flex-row sm:justify-end">
                        <button class="cancel-button cursor-pointer" type="button" {onclick} >{"Cancel"}</button>
                        <button class="submit-button cursor-pointer" type="submit">{"Create link "}<span aria-hidden="true">{"→"}</span></button>
                    </div>
                </form>
                {
                    if let Some(message) = (*error_message).clone() {
                        html! {
                        <p class="mt-4 text-sm text-red-700" role="alert">{message}</p>
                        }
                    } else {
                        Html::default()
                    }
                }
            </section>
        </main>
    }
}
