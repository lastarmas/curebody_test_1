use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn ProductsPage() -> impl IntoView {
    let query = use_query_map();
    let (search, set_search) = create_signal(String::new());
    let (current_page, set_current_page) = create_signal(1i64);

    let products_resource = create_resource(
        move || (current_page.get(), search.get()),
        |(page, search)| async move {
            let search_param = if search.is_empty() { None } else { Some(search.as_str()) };
            ApiClient::get_products(Some(page), None, search_param, None).await
        },
    );

    let categories_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_categories().await },
    );

    view! {
        <div class="bg-gray-50 min-h-screen">
            // Page Header
            <div class="bg-white border-b">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
                    <h1 class="text-3xl font-bold text-gray-900">"Tous nos produits"</h1>
                    <p class="mt-2 text-gray-600">
                        "Découvrez notre gamme complète de produits bien-être naturels"
                    </p>
                </div>
            </div>

            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
                <div class="flex flex-col lg:flex-row gap-8">
                    // Sidebar - Filters
                    <aside class="w-full lg:w-64 flex-shrink-0">
                        <div class="bg-white rounded-xl shadow-sm p-6 sticky top-24">
                            // Search
                            <div class="mb-6">
                                <label class="block text-sm font-medium text-gray-700 mb-2">
                                    "Rechercher"
                                </label>
                                <div class="relative">
                                    <input
                                        type="text"
                                        placeholder="Nom du produit..."
                                        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-emerald-500 focus:border-transparent"
                                        on:input=move |ev| {
                                            set_search.set(event_target_value(&ev));
                                            set_current_page.set(1);
                                        }
                                    />
                                    <SearchIcon/>
                                </div>
                            </div>

                            // Categories
                            <div class="mb-6">
                                <h3 class="text-sm font-medium text-gray-700 mb-3">"Catégories"</h3>
                                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                                    {move || categories_resource.get().map(|result| match result {
                                        Ok(categories) => view! {
                                            <ul class="space-y-2">
                                                <li>
                                                    <A
                                                        href="/produits"
                                                        class="block px-3 py-2 rounded-lg hover:bg-emerald-50 text-gray-700 hover:text-emerald-600"
                                                    >
                                                        "Tous les produits"
                                                    </A>
                                                </li>
                                                {categories.into_iter().map(|cat| {
                                                    let slug = cat.slug.clone();
                                                    view! {
                                                        <li>
                                                            <A
                                                                href=format!("/categories/{}", slug)
                                                                class="block px-3 py-2 rounded-lg hover:bg-emerald-50 text-gray-700 hover:text-emerald-600"
                                                            >
                                                                {cat.name}
                                                            </A>
                                                        </li>
                                                    }
                                                }).collect::<Vec<_>>()}
                                            </ul>
                                        }.into_view(),
                                        Err(_) => view! {}.into_view()
                                    })}
                                </Suspense>
                            </div>
                        </div>
                    </aside>

                    // Products Grid
                    <main class="flex-1">
                        <Suspense fallback=move || view! { <LoadingProductsGrid/> }>
                            {move || products_resource.get().map(|result| match result {
                                Ok(paginated) => {
                                    if paginated.data.is_empty() {
                                        view! {
                                            <EmptyState
                                                title="Aucun produit trouvé"
                                                description="Essayez de modifier vos critères de recherche"
                                            />
                                        }.into_view()
                                    } else {
                                        view! {
                                            <>
                                                // Products count
                                                <div class="mb-6 flex items-center justify-between">
                                                    <p class="text-gray-600">
                                                        {format!("{} produit(s) trouvé(s)", paginated.total)}
                                                    </p>
                                                </div>

                                                // Grid
                                                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
                                                    {paginated.data.into_iter().map(|product| {
                                                        view! { <ProductCard product=product /> }
                                                    }).collect::<Vec<_>>()}
                                                </div>

                                                // Pagination
                                                {if paginated.total_pages > 1 {
                                                    let total_pages = paginated.total_pages;
                                                    view! {
                                                        <div class="mt-8 flex justify-center space-x-2">
                                                            <button
                                                                on:click=move |_| set_current_page.update(|p| *p = (*p - 1).max(1))
                                                                disabled=move || current_page.get() <= 1
                                                                class="px-4 py-2 bg-white border border-gray-300 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed"
                                                            >
                                                                "Précédent"
                                                            </button>
                                                            <span class="px-4 py-2 text-gray-600">
                                                                {move || format!("Page {} sur {}", current_page.get(), total_pages)}
                                                            </span>
                                                            <button
                                                                on:click=move |_| set_current_page.update(|p| *p = (*p + 1).min(total_pages))
                                                                disabled=move || current_page.get() >= total_pages
                                                                class="px-4 py-2 bg-white border border-gray-300 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed"
                                                            >
                                                                "Suivant"
                                                            </button>
                                                        </div>
                                                    }.into_view()
                                                } else {
                                                    view! {}.into_view()
                                                }}
                                            </>
                                        }.into_view()
                                    }
                                }
                                Err(e) => view! {
                                    <ErrorMessage message=e/>
                                }.into_view()
                            })}
                        </Suspense>
                    </main>
                </div>
            </div>
        </div>
    }
}
