use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn CategoryPage() -> impl IntoView {
    let params = use_params_map();
    let (current_page, set_current_page) = create_signal(1i64);

    let slug = move || params.get().get("slug").cloned().unwrap_or_default();

    let category_resource = create_resource(
        move || slug(),
        |slug| async move { ApiClient::get_category_by_slug(&slug).await },
    );

    let products_resource = create_resource(
        move || (slug(), current_page.get()),
        |(slug, page)| async move {
            ApiClient::get_products(Some(page), Some(&slug), None, None).await
        },
    );

    view! {
        <div class="bg-gray-50 min-h-screen">
            <Suspense fallback=move || view! { <LoadingPage/> }>
                {move || category_resource.get().map(|result| match result {
                    Ok(category) => view! {
                        // Category Header
                        <div class="bg-gradient-to-br from-emerald-600 to-teal-600 text-white">
                            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-16">
                                <nav class="mb-4">
                                    <ol class="flex items-center space-x-2 text-sm text-emerald-100">
                                        <li><A href="/" class="hover:text-white">"Accueil"</A></li>
                                        <li>"/"</li>
                                        <li class="text-white font-medium">{category.name.clone()}</li>
                                    </ol>
                                </nav>
                                <h1 class="text-4xl font-bold">{category.name.clone()}</h1>
                                {if let Some(description) = &category.description {
                                    view! {
                                        <p class="mt-4 text-lg text-emerald-100 max-w-2xl">
                                            {description.clone()}
                                        </p>
                                    }.into_view()
                                } else {
                                    view! {}.into_view()
                                }}
                            </div>
                        </div>

                        // Products Grid
                        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12">
                            <Suspense fallback=move || view! { <LoadingProductsGrid/> }>
                                {move || products_resource.get().map(|result| match result {
                                    Ok(paginated) => {
                                        if paginated.data.is_empty() {
                                            view! {
                                                <EmptyState
                                                    title="Aucun produit"
                                                    description="Cette catégorie ne contient pas encore de produits."
                                                />
                                            }.into_view()
                                        } else {
                                            view! {
                                                <>
                                                    <div class="mb-6">
                                                        <p class="text-gray-600">
                                                            {format!("{} produit(s)", paginated.total)}
                                                        </p>
                                                    </div>

                                                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
                                                        {paginated.data.into_iter().map(|product| {
                                                            view! { <ProductCard product=product /> }
                                                        }).collect::<Vec<_>>()}
                                                    </div>

                                                    {if paginated.total_pages > 1 {
                                                        let total_pages = paginated.total_pages;
                                                        view! {
                                                            <div class="mt-8 flex justify-center space-x-2">
                                                                <button
                                                                    on:click=move |_| set_current_page.update(|p| *p = (*p - 1).max(1))
                                                                    disabled=move || current_page.get() <= 1
                                                                    class="px-4 py-2 bg-white border rounded-lg hover:bg-gray-50 disabled:opacity-50"
                                                                >
                                                                    "Précédent"
                                                                </button>
                                                                <span class="px-4 py-2">
                                                                    {move || format!("Page {} sur {}", current_page.get(), total_pages)}
                                                                </span>
                                                                <button
                                                                    on:click=move |_| set_current_page.update(|p| *p = (*p + 1).min(total_pages))
                                                                    disabled=move || current_page.get() >= total_pages
                                                                    class="px-4 py-2 bg-white border rounded-lg hover:bg-gray-50 disabled:opacity-50"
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
                                    Err(e) => view! { <ErrorMessage message=e/> }.into_view()
                                })}
                            </Suspense>
                        </div>
                    }.into_view(),
                    Err(e) => view! {
                        <div class="max-w-7xl mx-auto px-4 py-12">
                            <ErrorMessage message=e/>
                        </div>
                    }.into_view()
                })}
            </Suspense>
        </div>
    }
}
