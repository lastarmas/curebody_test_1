use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn AccountPage() -> impl IntoView {
    let profile_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_profile().await },
    );

    view! {
        <div class="bg-gray-50 min-h-screen py-8">
            <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
                <h1 class="text-3xl font-bold text-gray-900 mb-8">"Mon Compte"</h1>

                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                    {move || profile_resource.get().map(|result| match result {
                        Ok(user) => view! {
                            <div class="grid md:grid-cols-3 gap-8">
                                // Sidebar Navigation
                                <div class="md:col-span-1">
                                    <div class="bg-white rounded-2xl shadow-sm p-6">
                                        <div class="text-center mb-6">
                                            <div class="w-20 h-20 mx-auto bg-emerald-100 rounded-full flex items-center justify-center mb-4">
                                                <span class="text-3xl text-emerald-600">
                                                    {user.first_name.chars().next().unwrap_or('U').to_uppercase().to_string()}
                                                </span>
                                            </div>
                                            <h2 class="font-semibold text-gray-900">
                                                {format!("{} {}", user.first_name, user.last_name)}
                                            </h2>
                                            <p class="text-sm text-gray-500">{user.email.clone()}</p>
                                        </div>

                                        <nav class="space-y-2">
                                            <A
                                                href="/compte"
                                                class="block px-4 py-2 rounded-lg bg-emerald-50 text-emerald-700 font-medium"
                                            >
                                                "Informations personnelles"
                                            </A>
                                            <A
                                                href="/commandes"
                                                class="block px-4 py-2 rounded-lg text-gray-700 hover:bg-gray-50"
                                            >
                                                "Mes commandes"
                                            </A>
                                            <A
                                                href="/panier"
                                                class="block px-4 py-2 rounded-lg text-gray-700 hover:bg-gray-50"
                                            >
                                                "Mon panier"
                                            </A>
                                        </nav>
                                    </div>
                                </div>

                                // Profile Information
                                <div class="md:col-span-2">
                                    <div class="bg-white rounded-2xl shadow-sm p-8">
                                        <h2 class="text-xl font-semibold text-gray-900 mb-6">
                                            "Informations personnelles"
                                        </h2>

                                        <form class="space-y-6">
                                            <div class="grid grid-cols-2 gap-4">
                                                <div>
                                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                                        "Prénom"
                                                    </label>
                                                    <input
                                                        type="text"
                                                        value=user.first_name.clone()
                                                        class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                    />
                                                </div>
                                                <div>
                                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                                        "Nom"
                                                    </label>
                                                    <input
                                                        type="text"
                                                        value=user.last_name.clone()
                                                        class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                    />
                                                </div>
                                            </div>

                                            <div>
                                                <label class="block text-sm font-medium text-gray-700 mb-2">
                                                    "Email"
                                                </label>
                                                <input
                                                    type="email"
                                                    value=user.email.clone()
                                                    disabled
                                                    class="w-full px-4 py-3 border border-gray-200 rounded-lg bg-gray-50 text-gray-500"
                                                />
                                            </div>

                                            <div>
                                                <label class="block text-sm font-medium text-gray-700 mb-2">
                                                    "Téléphone"
                                                </label>
                                                <input
                                                    type="tel"
                                                    value=user.phone.clone().unwrap_or_default()
                                                    placeholder="06 00 00 00 00"
                                                    class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                />
                                            </div>

                                            <hr/>

                                            <h3 class="text-lg font-semibold text-gray-900">"Adresse de livraison"</h3>

                                            <div>
                                                <label class="block text-sm font-medium text-gray-700 mb-2">
                                                    "Adresse"
                                                </label>
                                                <input
                                                    type="text"
                                                    value=user.address.clone().unwrap_or_default()
                                                    class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                />
                                            </div>

                                            <div class="grid grid-cols-2 gap-4">
                                                <div>
                                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                                        "Ville"
                                                    </label>
                                                    <input
                                                        type="text"
                                                        value=user.city.clone().unwrap_or_default()
                                                        class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                    />
                                                </div>
                                                <div>
                                                    <label class="block text-sm font-medium text-gray-700 mb-2">
                                                        "Code postal"
                                                    </label>
                                                    <input
                                                        type="text"
                                                        value=user.postal_code.clone().unwrap_or_default()
                                                        class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                    />
                                                </div>
                                            </div>

                                            <div>
                                                <label class="block text-sm font-medium text-gray-700 mb-2">
                                                    "Pays"
                                                </label>
                                                <input
                                                    type="text"
                                                    value=user.country.clone().unwrap_or("France".to_string())
                                                    class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500"
                                                />
                                            </div>

                                            <div class="pt-4">
                                                <button
                                                    type="submit"
                                                    class="px-6 py-3 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-700 transition-colors"
                                                >
                                                    "Enregistrer les modifications"
                                                </button>
                                            </div>
                                        </form>
                                    </div>
                                </div>
                            </div>
                        }.into_view(),
                        Err(_) => view! {
                            <div class="bg-white rounded-2xl shadow-sm p-12 text-center">
                                <div class="text-6xl mb-4">"🔐"</div>
                                <h2 class="text-xl font-semibold text-gray-900 mb-2">
                                    "Connectez-vous"
                                </h2>
                                <p class="text-gray-600 mb-6">
                                    "Connectez-vous pour accéder à votre compte"
                                </p>
                                <A
                                    href="/connexion"
                                    class="inline-flex items-center px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                                >
                                    "Se connecter"
                                </A>
                            </div>
                        }.into_view()
                    })}
                </Suspense>
            </div>
        </div>
    }
}
