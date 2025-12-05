use console_error_panic_hook;
use leptos::{prelude::*};

fn main() {
    leptos::mount::mount_to_body(App);
    console_error_panic_hook::set_once();
}

#[component]
fn App() -> impl IntoView{
    view!{
        <SimpleCounter/>
    }
}

#[component]
fn SimpleCounter() -> impl IntoView{
    let (count, set_count) = signal(0); 

    view!{
        <div class="counter-container">
            <p> "count: " {move || count.get()}</p>
            <button on:click=move |_| {*set_count.write() += 1;} class:counter-button class:button-black={move || count.get() % 2 == 0}> "increase" </button>
        </div>
    }
}