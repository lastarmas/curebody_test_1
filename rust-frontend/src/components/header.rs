use leptos::*;
use leptos_router::*;

use super::icons::*;
use crate::api::ApiClient;

#[component]
pub fn Header() -> impl IntoView {
    let (is_menu_open, set_menu_open) = create_signal(false);
    let (is_authenticated, set_authenticated) = create_signal(ApiClient::is_authenticated());

    let toggle_menu = move |_| {
        set_menu_open.update(|v| *v = !*v);
    };

    let handle_logout = move |_| {
        spawn_local(async move {
            let _ = ApiClient::logout().await;
            set_authenticated.set(false);
        });
    };

    view! {
        <header class="bg-white shadow-sm sticky top-0 z-50">
            <nav class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="flex justify-between h-16">
                    // Logo
                    <div class="flex items-center">
                        <A href="/" class="flex items-center space-x-2">
                            <span class="text-emerald-600">
                                <LeafIcon/>
                            </span>
                            <span class="text-2xl font-bold text-emerald-600">"Curebidy"</span>
                        </A>
                    </div>

                    // Navigation Desktop
                    <div class="hidden md:flex items-center space-x-8">
                        <A href="/produits" class="text-gray-700 hover:text-emerald-600 transition-colors">
                            "Produits"
                        </A>
                        <A href="/cures" class="text-gray-700 hover:text-emerald-600 transition-colors">
                            "Nos Cures"
                        </A>
                        <A href="/categories/detox" class="text-gray-700 hover:text-emerald-600 transition-colors">
                            "Détox"
                        </A>
                        <A href="/categories/beaute" class="text-gray-700 hover:text-emerald-600 transition-colors">
                            "Beauté"
                        </A>
                        <A href="/categories/bien-etre" class="text-gray-700 hover:text-emerald-600 transition-colors">
                            "Bien-être"
                        </A>
                    </div>

                    // Actions
                    <div class="flex items-center space-x-4">
                        // Search
                        <button class="p-2 text-gray-600 hover:text-emerald-600 transition-colors">
                            <SearchIcon/>
                        </button>

                        // Cart
                        <A href="/panier" class="p-2 text-gray-600 hover:text-emerald-600 transition-colors relative">
                            <ShoppingCartIcon/>
                        </A>

                        // User
                        {move || if is_authenticated.get() {
                            view! {
                                <div class="hidden md:flex items-center space-x-2">
                                    <A href="/compte" class="p-2 text-gray-600 hover:text-emerald-600 transition-colors">
                                        <UserIcon/>
                                    </A>
                                    <button
                                        on:click=handle_logout
                                        class="text-sm text-gray-600 hover:text-emerald-600"
                                    >
                                        "Déconnexion"
                                    </button>
                                </div>
                            }.into_view()
                        } else {
                            view! {
                                <div class="hidden md:flex items-center space-x-2">
                                    <A href="/connexion" class="text-sm text-gray-600 hover:text-emerald-600">
                                        "Connexion"
                                    </A>
                                    <A
                                        href="/inscription"
                                        class="bg-emerald-600 text-white px-4 py-2 rounded-lg text-sm hover:bg-emerald-700 transition-colors"
                                    >
                                        "Inscription"
                                    </A>
                                </div>
                            }.into_view()
                        }}

                        // Mobile menu button
                        <button
                            on:click=toggle_menu
                            class="md:hidden p-2 text-gray-600 hover:text-emerald-600"
                        >
                            {move || if is_menu_open.get() {
                                view! { <CloseIcon/> }.into_view()
                            } else {
                                view! { <MenuIcon/> }.into_view()
                            }}
                        </button>
                    </div>
                </div>

                // Mobile Navigation
                {move || if is_menu_open.get() {
                    view! {
                        <div class="md:hidden py-4 border-t">
                            <div class="flex flex-col space-y-4">
                                <A href="/produits" class="text-gray-700 hover:text-emerald-600">
                                    "Produits"
                                </A>
                                <A href="/cures" class="text-gray-700 hover:text-emerald-600">
                                    "Nos Cures"
                                </A>
                                <A href="/categories/detox" class="text-gray-700 hover:text-emerald-600">
                                    "Détox"
                                </A>
                                <A href="/categories/beaute" class="text-gray-700 hover:text-emerald-600">
                                    "Beauté"
                                </A>
                                <A href="/categories/bien-etre" class="text-gray-700 hover:text-emerald-600">
                                    "Bien-être"
                                </A>
                                <hr class="my-2"/>
                                {move || if is_authenticated.get() {
                                    view! {
                                        <>
                                            <A href="/compte" class="text-gray-700 hover:text-emerald-600">
                                                "Mon Compte"
                                            </A>
                                            <A href="/commandes" class="text-gray-700 hover:text-emerald-600">
                                                "Mes Commandes"
                                            </A>
                                            <button
                                                on:click=handle_logout
                                                class="text-left text-gray-700 hover:text-emerald-600"
                                            >
                                                "Déconnexion"
                                            </button>
                                        </>
                                    }.into_view()
                                } else {
                                    view! {
                                        <>
                                            <A href="/connexion" class="text-gray-700 hover:text-emerald-600">
                                                "Connexion"
                                            </A>
                                            <A href="/inscription" class="text-emerald-600 font-semibold">
                                                "Inscription"
                                            </A>
                                        </>
                                    }.into_view()
                                }}
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {}.into_view()
                }}
            </nav>
        </header>
    }
}
