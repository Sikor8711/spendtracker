use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let (email, set_email) = signal("".to_string());
    view! {
        <div>
            <h1 class="">"Spend tracke, track your money take controle over your life"</h1>
        </div>
        <div>
            <h2>"Login"</h2>
            <form action="">
                <input
                    class="border border-black rounded"
                    on:input:target=move |ev| { set_email.set(ev.target().value()) }
                    type="email"
                />
            </form>
        </div>
    }
}
