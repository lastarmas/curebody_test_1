use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn ProductDetailPage() -> impl IntoView {
    let params = use_params_map();
    let (quantity, set_quantity) = create_signal(1);
    let (is_adding, set_adding) = create_signal(false);
    let (message, set_message) = create_signal(Option::<String>::None);

    let product_resource = create_resource(
        move || params.get().get("slug").cloned().unwrap_or_default(),
        |slug| async move { ApiClient::get_product_by_slug(&slug).await },
    );

    let add_to_cart = move |product_id: uuid::Uuid| {
        set_adding.set(true);
        let qty = quantity.get();

        spawn_local(async move {
            match ApiClient::add_to_cart(product_id, qty).await {
                Ok(_) => {
                    set_message.set(Some("Produit ajouté au panier !".to_string()));
                }
                Err(e) => {
                    set_message.set(Some(format!("Erreur: {}", e)));
                }
            }
            set_adding.set(false);

            // Clear message after 3 seconds
            gloo_timers::future::TimeoutFuture::new(3000).await;
            set_message.set(None);
        });
    };

    view! {
        <div class="bg-gray-50 min-h-screen py-8">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <Suspense fallback=move || view! { <LoadingPage/> }>
                    {move || product_resource.get().map(|result| match result {
                        Ok(product) => {
                            let price: f64 = product.price.parse().unwrap_or(0.0);
                            let compare_price: Option<f64> = product.compare_at_price.as_ref().and_then(|p| p.parse().ok());
                            let product_id = product.id;
                            let rating = product.rating.unwrap_or(0.0);
                            let full_stars = rating.floor() as usize;

                            view! {
                                // Breadcrumb
                                <nav class="mb-8">
                                    <ol class="flex items-center space-x-2 text-sm text-gray-500">
                                        <li><A href="/" class="hover:text-emerald-600">"Accueil"</A></li>
                                        <li>"/"</li>
                                        <li><A href="/produits" class="hover:text-emerald-600">"Produits"</A></li>
                                        <li>"/"</li>
                                        <li class="text-gray-900 font-medium">{product.name.clone()}</li>
                                    </ol>
                                </nav>

                                <div class="bg-white rounded-2xl shadow-sm overflow-hidden">
                                    <div class="grid lg:grid-cols-2 gap-8 p-8">
                                        // Product Image
                                        <div class="relative aspect-square bg-gray-100 rounded-xl overflow-hidden">
                                            {if let Some(image_url) = &product.image_url {
                                                view! {
                                                    <img
                                                        src=image_url.clone()
                                                        alt=product.name.clone()
                                                        class="w-full h-full object-cover"
                                                    />
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <div class="w-full h-full flex items-center justify-center bg-gradient-to-br from-emerald-50 to-teal-50">
                                                        <span class="text-9xl">"🌿"</span>
                                                    </div>
                                                }.into_view()
                                            }}

                                            {if product.is_featured {
                                                view! {
                                                    <span class="absolute top-4 left-4 bg-emerald-600 text-white text-sm font-medium px-3 py-1 rounded-full">
                                                        "Populaire"
                                                    </span>
                                                }.into_view()
                                            } else {
                                                view! {}.into_view()
                                            }}
                                        </div>

                                        // Product Info
                                        <div class="flex flex-col">
                                            // Category
                                            {if let Some(category) = &product.category {
                                                view! {
                                                    <A
                                                        href=format!("/categories/{}", category.slug)
                                                        class="text-sm text-emerald-600 font-medium uppercase tracking-wide hover:underline"
                                                    >
                                                        {category.name.clone()}
                                                    </A>
                                                }.into_view()
                                            } else {
                                                view! {}.into_view()
                                            }}

                                            // Name
                                            <h1 class="mt-2 text-3xl font-bold text-gray-900">
                                                {product.name.clone()}
                                            </h1>

                                            // Rating
                                            {if product.reviews_count > 0 {
                                                view! {
                                                    <div class="flex items-center mt-4 space-x-1">
                                                        {(0..5).map(|i| {
                                                            view! { <StarIcon filled=i < full_stars /> }
                                                        }).collect::<Vec<_>>()}
                                                        <span class="text-sm text-gray-500 ml-2">
                                                            {format!("{:.1} ({} avis)", rating, product.reviews_count)}
                                                        </span>
                                                    </div>
                                                }.into_view()
                                            } else {
                                                view! {}.into_view()
                                            }}

                                            // Price
                                            <div class="mt-6 flex items-center space-x-4">
                                                <span class="text-3xl font-bold text-emerald-600">
                                                    {format!("{:.2}€", price)}
                                                </span>
                                                {if let Some(cp) = compare_price {
                                                    if cp > price {
                                                        view! {
                                                            <span class="text-xl text-gray-400 line-through">
                                                                {format!("{:.2}€", cp)}
                                                            </span>
                                                            <span class="bg-red-100 text-red-600 text-sm font-medium px-2 py-1 rounded">
                                                                {format!("-{}%", ((1.0 - price / cp) * 100.0) as i32)}
                                                            </span>
                                                        }.into_view()
                                                    } else {
                                                        view! {}.into_view()
                                                    }
                                                } else {
                                                    view! {}.into_view()
                                                }}
                                            </div>

                                            // Short Description
                                            {if let Some(short_desc) = &product.short_description {
                                                view! {
                                                    <p class="mt-6 text-gray-600">
                                                        {short_desc.clone()}
                                                    </p>
                                                }.into_view()
                                            } else {
                                                view! {}.into_view()
                                            }}

                                            // Stock Status
                                            <div class="mt-6">
                                                {if product.quantity > 0 {
                                                    view! {
                                                        <div class="flex items-center text-green-600">
                                                            <svg class="w-5 h-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
                                                            </svg>
                                                            "En stock"
                                                        </div>
                                                    }.into_view()
                                                } else {
                                                    view! {
                                                        <div class="flex items-center text-red-500">
                                                            <svg class="w-5 h-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                                                            </svg>
                                                            "Rupture de stock"
                                                        </div>
                                                    }.into_view()
                                                }}
                                            </div>

                                            // Quantity + Add to Cart
                                            <div class="mt-8 flex items-center space-x-4">
                                                <div class="flex items-center border border-gray-300 rounded-lg">
                                                    <button
                                                        on:click=move |_| set_quantity.update(|q| *q = (*q - 1).max(1))
                                                        class="px-4 py-2 text-gray-600 hover:text-gray-900"
                                                    >
                                                        "-"
                                                    </button>
                                                    <span class="px-4 py-2 font-medium">
                                                        {move || quantity.get()}
                                                    </span>
                                                    <button
                                                        on:click=move |_| set_quantity.update(|q| *q += 1)
                                                        class="px-4 py-2 text-gray-600 hover:text-gray-900"
                                                    >
                                                        "+"
                                                    </button>
                                                </div>

                                                <button
                                                    on:click=move |_| add_to_cart(product_id)
                                                    disabled=move || is_adding.get() || product.quantity <= 0
                                                    class="flex-1 px-8 py-3 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                                                >
                                                    {move || if is_adding.get() { "Ajout en cours..." } else { "Ajouter au panier" }}
                                                </button>
                                            </div>

                                            // Message
                                            {move || message.get().map(|msg| view! {
                                                <div class="mt-4 p-4 bg-emerald-50 text-emerald-700 rounded-lg">
                                                    {msg}
                                                </div>
                                            })}

                                            // Description
                                            <div class="mt-8 pt-8 border-t">
                                                <h2 class="text-xl font-semibold text-gray-900 mb-4">"Description"</h2>
                                                <div class="prose text-gray-600">
                                                    {product.description.clone()}
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            }.into_view()
                        }
                        Err(e) => view! {
                            <ErrorMessage message=e/>
                        }.into_view()
                    })}
                </Suspense>
            </div>
        </div>
    }
}
