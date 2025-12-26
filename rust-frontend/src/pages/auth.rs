use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::LeafIcon;

#[component]
pub fn LoginPage() -> impl IntoView {
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (error, set_error) = create_signal(Option::<String>::None);
    let (is_loading, set_loading) = create_signal(false);

    let navigate = use_navigate();

    let handle_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        set_loading.set(true);
        set_error.set(None);

        let email_val = email.get();
        let password_val = password.get();
        let navigate = navigate.clone();

        spawn_local(async move {
            match ApiClient::login(&email_val, &password_val).await {
                Ok(_) => {
                    navigate("/", Default::default());
                }
                Err(e) => {
                    set_error.set(Some(e));
                }
            }
            set_loading.set(false);
        });
    };

    view! {
        <div class="min-h-screen bg-gray-50 flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full">
                // Logo
                <div class="text-center mb-8">
                    <A href="/" class="inline-flex items-center space-x-2">
                        <span class="text-emerald-600">
                            <LeafIcon/>
                        </span>
                        <span class="text-2xl font-bold text-emerald-600">"Curebidy"</span>
                    </A>
                </div>

                <div class="bg-white rounded-2xl shadow-sm p-8">
                    <h1 class="text-2xl font-bold text-gray-900 text-center mb-6">
                        "Connexion"
                    </h1>

                    {move || error.get().map(|e| view! {
                        <div class="mb-4 p-4 bg-red-50 border border-red-200 text-red-700 rounded-lg">
                            {e}
                        </div>
                    })}

                    <form on:submit=handle_submit class="space-y-6">
                        <div>
                            <label for="email" class="block text-sm font-medium text-gray-700 mb-2">
                                "Adresse email"
                            </label>
                            <input
                                type="email"
                                id="email"
                                required
                                class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                placeholder="votre@email.com"
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-700 mb-2">
                                "Mot de passe"
                            </label>
                            <input
                                type="password"
                                id="password"
                                required
                                class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                placeholder="••••••••"
                                on:input=move |ev| set_password.set(event_target_value(&ev))
                            />
                        </div>

                        <div class="flex items-center justify-between">
                            <label class="flex items-center">
                                <input type="checkbox" class="rounded text-emerald-600 focus:ring-emerald-500"/>
                                <span class="ml-2 text-sm text-gray-600">"Se souvenir de moi"</span>
                            </label>
                            <a href="#" class="text-sm text-emerald-600 hover:underline">
                                "Mot de passe oublié ?"
                            </a>
                        </div>

                        <button
                            type="submit"
                            disabled=move || is_loading.get()
                            class="w-full py-3 px-4 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                        >
                            {move || if is_loading.get() { "Connexion en cours..." } else { "Se connecter" }}
                        </button>
                    </form>

                    <p class="mt-6 text-center text-gray-600">
                        "Pas encore de compte ? "
                        <A href="/inscription" class="text-emerald-600 hover:underline font-medium">
                            "Créer un compte"
                        </A>
                    </p>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn RegisterPage() -> impl IntoView {
    let (first_name, set_first_name) = create_signal(String::new());
    let (last_name, set_last_name) = create_signal(String::new());
    let (email, set_email) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (confirm_password, set_confirm_password) = create_signal(String::new());
    let (newsletter, set_newsletter) = create_signal(false);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (is_loading, set_loading) = create_signal(false);

    let navigate = use_navigate();

    let handle_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();

        if password.get() != confirm_password.get() {
            set_error.set(Some("Les mots de passe ne correspondent pas".to_string()));
            return;
        }

        if password.get().len() < 8 {
            set_error.set(Some("Le mot de passe doit contenir au moins 8 caractères".to_string()));
            return;
        }

        set_loading.set(true);
        set_error.set(None);

        let first_name_val = first_name.get();
        let last_name_val = last_name.get();
        let email_val = email.get();
        let password_val = password.get();
        let newsletter_val = newsletter.get();
        let navigate = navigate.clone();

        spawn_local(async move {
            match ApiClient::register(
                &email_val,
                &password_val,
                &first_name_val,
                &last_name_val,
                None,
                newsletter_val,
            )
            .await
            {
                Ok(_) => {
                    navigate("/", Default::default());
                }
                Err(e) => {
                    set_error.set(Some(e));
                }
            }
            set_loading.set(false);
        });
    };

    view! {
        <div class="min-h-screen bg-gray-50 flex items-center justify-center py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full">
                // Logo
                <div class="text-center mb-8">
                    <A href="/" class="inline-flex items-center space-x-2">
                        <span class="text-emerald-600">
                            <LeafIcon/>
                        </span>
                        <span class="text-2xl font-bold text-emerald-600">"Curebidy"</span>
                    </A>
                </div>

                <div class="bg-white rounded-2xl shadow-sm p-8">
                    <h1 class="text-2xl font-bold text-gray-900 text-center mb-6">
                        "Créer un compte"
                    </h1>

                    {move || error.get().map(|e| view! {
                        <div class="mb-4 p-4 bg-red-50 border border-red-200 text-red-700 rounded-lg">
                            {e}
                        </div>
                    })}

                    <form on:submit=handle_submit class="space-y-4">
                        <div class="grid grid-cols-2 gap-4">
                            <div>
                                <label for="first_name" class="block text-sm font-medium text-gray-700 mb-2">
                                    "Prénom"
                                </label>
                                <input
                                    type="text"
                                    id="first_name"
                                    required
                                    class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                    on:input=move |ev| set_first_name.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label for="last_name" class="block text-sm font-medium text-gray-700 mb-2">
                                    "Nom"
                                </label>
                                <input
                                    type="text"
                                    id="last_name"
                                    required
                                    class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                    on:input=move |ev| set_last_name.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <div>
                            <label for="email" class="block text-sm font-medium text-gray-700 mb-2">
                                "Adresse email"
                            </label>
                            <input
                                type="email"
                                id="email"
                                required
                                class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                placeholder="votre@email.com"
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-700 mb-2">
                                "Mot de passe"
                            </label>
                            <input
                                type="password"
                                id="password"
                                required
                                minlength="8"
                                class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                placeholder="Minimum 8 caractères"
                                on:input=move |ev| set_password.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label for="confirm_password" class="block text-sm font-medium text-gray-700 mb-2">
                                "Confirmer le mot de passe"
                            </label>
                            <input
                                type="password"
                                id="confirm_password"
                                required
                                class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                on:input=move |ev| set_confirm_password.set(event_target_value(&ev))
                            />
                        </div>

                        <label class="flex items-center">
                            <input
                                type="checkbox"
                                class="rounded text-emerald-600 focus:ring-emerald-500"
                                on:change=move |ev| set_newsletter.set(event_target_checked(&ev))
                            />
                            <span class="ml-2 text-sm text-gray-600">
                                "Je souhaite recevoir la newsletter"
                            </span>
                        </label>

                        <button
                            type="submit"
                            disabled=move || is_loading.get()
                            class="w-full py-3 px-4 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                        >
                            {move || if is_loading.get() { "Création en cours..." } else { "Créer mon compte" }}
                        </button>
                    </form>

                    <p class="mt-6 text-center text-gray-600">
                        "Déjà un compte ? "
                        <A href="/connexion" class="text-emerald-600 hover:underline font-medium">
                            "Se connecter"
                        </A>
                    </p>
                </div>
            </div>
        </div>
    }
}
