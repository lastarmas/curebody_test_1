use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn HomePage() -> impl IntoView {
    let products_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_featured_products().await },
    );

    let categories_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_categories().await },
    );

    view! {
        // Hero Section
        <Hero/>

        // Featured Products Section
        <section class="py-16 bg-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-12">
                    <h2 class="text-3xl font-bold text-gray-900">"Produits Populaires"</h2>
                    <p class="mt-4 text-lg text-gray-600">
                        "Découvrez nos produits les plus appréciés par nos clients"
                    </p>
                </div>

                <Suspense fallback=move || view! { <LoadingProductsGrid/> }>
                    {move || products_resource.get().map(|result| match result {
                        Ok(products) => view! {
                            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                                {products.into_iter().map(|product| {
                                    view! { <ProductCard product=product /> }
                                }).collect::<Vec<_>>()}
                            </div>
                        }.into_view(),
                        Err(e) => view! {
                            <ErrorMessage message=e/>
                        }.into_view()
                    })}
                </Suspense>

                <div class="text-center mt-8">
                    <A
                        href="/produits"
                        class="inline-flex items-center px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                    >
                        "Voir tous les produits"
                        <svg class="w-5 h-5 ml-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
                        </svg>
                    </A>
                </div>
            </div>
        </section>

        // Categories Section
        <section class="py-16 bg-gray-50">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-12">
                    <h2 class="text-3xl font-bold text-gray-900">"Nos Catégories"</h2>
                    <p class="mt-4 text-lg text-gray-600">
                        "Explorez nos différentes gammes de produits bien-être"
                    </p>
                </div>

                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                    {move || categories_resource.get().map(|result| match result {
                        Ok(categories) => view! {
                            <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
                                {categories.into_iter().map(|category| {
                                    view! { <CategoryCard category=category /> }
                                }).collect::<Vec<_>>()}
                            </div>
                        }.into_view(),
                        Err(_) => view! {
                            // Fallback static categories
                            <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
                                <CategoryCardSimple name="Détox".to_string() slug="detox".to_string() description=Some("Purifier l'organisme".to_string()) />
                                <CategoryCardSimple name="Beauté".to_string() slug="beaute".to_string() description=Some("Éclat naturel".to_string()) />
                                <CategoryCardSimple name="Immunité".to_string() slug="immunite".to_string() description=Some("Défenses naturelles".to_string()) />
                                <CategoryCardSimple name="Minceur".to_string() slug="minceur".to_string() description=Some("Silhouette affinée".to_string()) />
                                <CategoryCardSimple name="Bien-être".to_string() slug="bien-etre".to_string() description=Some("Équilibre quotidien".to_string()) />
                                <CategoryCardSimple name="Soins".to_string() slug="soins".to_string() description=Some("Soins naturels".to_string()) />
                            </div>
                        }.into_view()
                    })}
                </Suspense>
            </div>
        </section>

        // Benefits Section
        <section class="py-16 bg-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="grid grid-cols-1 md:grid-cols-3 gap-8">
                    <div class="text-center p-6">
                        <div class="w-16 h-16 mx-auto mb-4 bg-emerald-100 rounded-full flex items-center justify-center">
                            <span class="text-3xl">"🌿"</span>
                        </div>
                        <h3 class="text-xl font-semibold text-gray-900 mb-2">"100% Naturel"</h3>
                        <p class="text-gray-600">
                            "Tous nos produits sont formulés avec des ingrédients naturels et biologiques."
                        </p>
                    </div>
                    <div class="text-center p-6">
                        <div class="w-16 h-16 mx-auto mb-4 bg-emerald-100 rounded-full flex items-center justify-center">
                            <span class="text-3xl">"🚚"</span>
                        </div>
                        <h3 class="text-xl font-semibold text-gray-900 mb-2">"Livraison Gratuite"</h3>
                        <p class="text-gray-600">
                            "Livraison offerte dès 50€ d'achat partout en France métropolitaine."
                        </p>
                    </div>
                    <div class="text-center p-6">
                        <div class="w-16 h-16 mx-auto mb-4 bg-emerald-100 rounded-full flex items-center justify-center">
                            <span class="text-3xl">"💬"</span>
                        </div>
                        <h3 class="text-xl font-semibold text-gray-900 mb-2">"Conseils Experts"</h3>
                        <p class="text-gray-600">
                            "Notre équipe de naturopathes vous accompagne dans votre parcours bien-être."
                        </p>
                    </div>
                </div>
            </div>
        </section>

        // Newsletter Section
        <section class="py-16 bg-gradient-to-br from-emerald-600 to-teal-600">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
                <h2 class="text-3xl font-bold text-white mb-4">
                    "Rejoignez notre communauté"
                </h2>
                <p class="text-emerald-100 mb-8 max-w-xl mx-auto">
                    "Inscrivez-vous à notre newsletter pour recevoir nos conseils bien-être "
                    "et bénéficier d'offres exclusives."
                </p>
                <form class="max-w-md mx-auto flex gap-4">
                    <input
                        type="email"
                        placeholder="Votre adresse email"
                        class="flex-1 px-4 py-3 rounded-lg focus:outline-none focus:ring-2 focus:ring-white"
                    />
                    <button
                        type="submit"
                        class="px-6 py-3 bg-white text-emerald-600 font-semibold rounded-lg hover:bg-emerald-50 transition-colors"
                    >
                        "S'inscrire"
                    </button>
                </form>
            </div>
        </section>
    }
}
