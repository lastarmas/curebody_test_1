use leptos::*;
use leptos_router::*;

use crate::api::types::Product;
use super::icons::StarIcon;

#[component]
pub fn ProductCard(product: Product) -> impl IntoView {
    let price: f64 = product.price.parse().unwrap_or(0.0);
    let compare_price: Option<f64> = product.compare_at_price.as_ref().and_then(|p| p.parse().ok());
    let has_discount = compare_price.is_some() && compare_price.unwrap() > price;

    let rating = product.rating.unwrap_or(0.0);
    let full_stars = rating.floor() as usize;

    view! {
        <div class="group bg-white rounded-2xl shadow-sm hover:shadow-xl transition-all duration-300 overflow-hidden">
            // Image container
            <div class="relative aspect-square overflow-hidden bg-gray-100">
                {if let Some(image_url) = &product.image_url {
                    view! {
                        <img
                            src=image_url.clone()
                            alt=product.name.clone()
                            class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                        />
                    }.into_view()
                } else {
                    view! {
                        <div class="w-full h-full flex items-center justify-center bg-gradient-to-br from-emerald-50 to-teal-50">
                            <span class="text-6xl">"🌿"</span>
                        </div>
                    }.into_view()
                }}

                // Badges
                <div class="absolute top-3 left-3 flex flex-col gap-2">
                    {if product.is_featured {
                        view! {
                            <span class="bg-emerald-600 text-white text-xs font-medium px-2 py-1 rounded-full">
                                "Populaire"
                            </span>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                    {if has_discount {
                        let discount = ((1.0 - price / compare_price.unwrap()) * 100.0) as i32;
                        view! {
                            <span class="bg-red-500 text-white text-xs font-medium px-2 py-1 rounded-full">
                                {format!("-{}%", discount)}
                            </span>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                </div>

                // Quick add button
                <div class="absolute bottom-3 right-3 opacity-0 group-hover:opacity-100 transition-opacity">
                    <button class="bg-emerald-600 text-white p-3 rounded-full shadow-lg hover:bg-emerald-700 transition-colors">
                        <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
                        </svg>
                    </button>
                </div>
            </div>

            // Content
            <div class="p-4">
                // Category
                {if let Some(category) = &product.category {
                    view! {
                        <span class="text-xs text-emerald-600 font-medium uppercase tracking-wide">
                            {category.name.clone()}
                        </span>
                    }.into_view()
                } else {
                    view! {}.into_view()
                }}

                // Name
                <A href=format!("/produits/{}", product.slug.clone())>
                    <h3 class="mt-1 text-lg font-semibold text-gray-900 hover:text-emerald-600 transition-colors line-clamp-2">
                        {product.name.clone()}
                    </h3>
                </A>

                // Rating
                {if product.reviews_count > 0 {
                    view! {
                        <div class="flex items-center mt-2 space-x-1">
                            {(0..5).map(|i| {
                                view! { <StarIcon filled=i < full_stars /> }
                            }).collect::<Vec<_>>()}
                            <span class="text-sm text-gray-500 ml-2">
                                {format!("({})", product.reviews_count)}
                            </span>
                        </div>
                    }.into_view()
                } else {
                    view! {}.into_view()
                }}

                // Price
                <div class="mt-3 flex items-center space-x-2">
                    <span class="text-xl font-bold text-emerald-600">
                        {format!("{:.2}€", price)}
                    </span>
                    {if has_discount {
                        view! {
                            <span class="text-sm text-gray-400 line-through">
                                {format!("{:.2}€", compare_price.unwrap())}
                            </span>
                        }.into_view()
                    } else {
                        view! {}.into_view()
                    }}
                </div>

                // Stock status
                <div class="mt-2">
                    {if product.quantity > 0 {
                        view! {
                            <span class="text-sm text-green-600">"En stock"</span>
                        }.into_view()
                    } else {
                        view! {
                            <span class="text-sm text-red-500">"Rupture de stock"</span>
                        }.into_view()
                    }}
                </div>
            </div>
        </div>
    }
}
