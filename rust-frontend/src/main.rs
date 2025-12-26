use curebidy_frontend::App;
use leptos::*;

fn main() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");

    log::info!("🚀 Curebidy Frontend démarré");

    mount_to_body(|| view! { <App/> });
}
