use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn CureDetailPage() -> impl IntoView {
    let params = use_params_map();

    let cure_resource = create_resource(
        move || params.get().get("slug").cloned().unwrap_or_default(),
        |slug| async move { ApiClient::get_cure_by_slug(&slug).await },
    );

    view! {
        <div class="bg-gray-50 min-h-screen">
            <Suspense fallback=move || view! { <LoadingPage/> }>
                {move || cure_resource.get().map(|result| match result {
                    Ok(cure) => {
                        let price: f64 = cure.price.parse().unwrap_or(0.0);

                        view! {
                            // Hero
                            <div class="bg-gradient-to-br from-emerald-600 to-teal-600 text-white">
                                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-16">
                                    <nav class="mb-4">
                                        <ol class="flex items-center space-x-2 text-sm text-emerald-100">
                                            <li><A href="/" class="hover:text-white">"Accueil"</A></li>
                                            <li>"/"</li>
                                            <li><A href="/cures" class="hover:text-white">"Cures"</A></li>
                                            <li>"/"</li>
                                            <li class="text-white font-medium">{cure.name.clone()}</li>
                                        </ol>
                                    </nav>

                                    <div class="grid lg:grid-cols-2 gap-12 items-center">
                                        <div>
                                            <div class="flex items-center space-x-3 mb-4">
                                                <span class="bg-white/20 text-white text-sm font-medium px-3 py-1 rounded-full">
                                                    {format!("{} jours", cure.duration_days)}
                                                </span>
                                                <span class="bg-white/20 text-white text-sm font-medium px-3 py-1 rounded-full capitalize">
                                                    {cure.difficulty_level.clone()}
                                                </span>
                                            </div>

                                            <h1 class="text-4xl font-bold mb-4">{cure.name.clone()}</h1>
                                            <p class="text-lg text-emerald-100 mb-8">
                                                {cure.description.clone()}
                                            </p>

                                            <div class="flex items-center space-x-6">
                                                <span class="text-4xl font-bold">{format!("{:.2}€", price)}</span>
                                                <button class="px-8 py-3 bg-white text-emerald-600 font-semibold rounded-xl hover:bg-emerald-50 transition-colors">
                                                    "Commander cette cure"
                                                </button>
                                            </div>
                                        </div>

                                        <div class="bg-white/10 rounded-2xl p-8">
                                            {if let Some(image_url) = &cure.image_url {
                                                view! {
                                                    <img
                                                        src=image_url.clone()
                                                        alt=cure.name.clone()
                                                        class="w-full h-64 object-cover rounded-xl"
                                                    />
                                                }.into_view()
                                            } else {
                                                view! {
                                                    <div class="w-full h-64 flex items-center justify-center">
                                                        <span class="text-9xl">"🌿"</span>
                                                    </div>
                                                }.into_view()
                                            }}
                                        </div>
                                    </div>
                                </div>
                            </div>

                            // Content
                            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12">
                                // Benefits
                                {if let Some(benefits) = &cure.benefits {
                                    if let Some(benefits_array) = benefits.as_array() {
                                        view! {
                                            <div class="bg-white rounded-2xl shadow-sm p-8 mb-8">
                                                <h2 class="text-2xl font-bold text-gray-900 mb-6">"Bénéfices"</h2>
                                                <div class="grid md:grid-cols-2 lg:grid-cols-3 gap-4">
                                                    {benefits_array.iter().filter_map(|b| b.as_str()).map(|benefit| {
                                                        view! {
                                                            <div class="flex items-center p-4 bg-emerald-50 rounded-lg">
                                                                <svg class="w-6 h-6 text-emerald-600 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
                                                                </svg>
                                                                <span class="text-gray-700">{benefit.to_string()}</span>
                                                            </div>
                                                        }
                                                    }).collect::<Vec<_>>()}
                                                </div>
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {}.into_view()
                                    }
                                } else {
                                    view! {}.into_view()
                                }}

                                // Products in cure
                                {if let Some(products) = &cure.products {
                                    if !products.is_empty() {
                                        view! {
                                            <div class="bg-white rounded-2xl shadow-sm p-8">
                                                <h2 class="text-2xl font-bold text-gray-900 mb-6">"Produits inclus"</h2>
                                                <div class="space-y-4">
                                                    {products.iter().map(|cp| {
                                                        let price: f64 = cp.product.price.parse().unwrap_or(0.0);
                                                        view! {
                                                            <div class="flex items-center p-4 border rounded-xl hover:border-emerald-300 transition-colors">
                                                                // Image
                                                                <div class="w-16 h-16 bg-gray-100 rounded-lg overflow-hidden flex-shrink-0">
                                                                    {if let Some(image_url) = &cp.product.image_url {
                                                                        view! {
                                                                            <img
                                                                                src=image_url.clone()
                                                                                alt=cp.product.name.clone()
                                                                                class="w-full h-full object-cover"
                                                                            />
                                                                        }.into_view()
                                                                    } else {
                                                                        view! {
                                                                            <div class="w-full h-full flex items-center justify-center bg-emerald-50">
                                                                                <span class="text-2xl">"🌿"</span>
                                                                            </div>
                                                                        }.into_view()
                                                                    }}
                                                                </div>

                                                                // Info
                                                                <div class="flex-1 ml-4">
                                                                    <div class="flex items-center space-x-2">
                                                                        <span class="bg-emerald-100 text-emerald-700 text-xs font-medium px-2 py-1 rounded">
                                                                            {format!("Jour {}", cp.day_number)}
                                                                        </span>
                                                                        <span class="text-gray-500 text-sm">
                                                                            {format!("x{}", cp.quantity)}
                                                                        </span>
                                                                    </div>
                                                                    <A
                                                                        href=format!("/produits/{}", cp.product.slug)
                                                                        class="font-medium text-gray-900 hover:text-emerald-600"
                                                                    >
                                                                        {cp.product.name.clone()}
                                                                    </A>
                                                                    {if let Some(instructions) = &cp.instructions {
                                                                        view! {
                                                                            <p class="text-sm text-gray-500 mt-1">
                                                                                {instructions.clone()}
                                                                            </p>
                                                                        }.into_view()
                                                                    } else {
                                                                        view! {}.into_view()
                                                                    }}
                                                                </div>

                                                                // Price
                                                                <div class="text-right">
                                                                    <span class="text-emerald-600 font-medium">
                                                                        {format!("{:.2}€", price)}
                                                                    </span>
                                                                </div>
                                                            </div>
                                                        }
                                                    }).collect::<Vec<_>>()}
                                                </div>
                                            </div>
                                        }.into_view()
                                    } else {
                                        view! {}.into_view()
                                    }
                                } else {
                                    view! {}.into_view()
                                }}
                            </div>
                        }.into_view()
                    }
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
