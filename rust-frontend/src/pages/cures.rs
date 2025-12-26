use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn CuresPage() -> impl IntoView {
    let cures_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_cures(None).await },
    );

    view! {
        <div class="bg-gray-50 min-h-screen">
            // Hero Section
            <div class="bg-gradient-to-br from-emerald-600 to-teal-600 text-white">
                <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-16 text-center">
                    <h1 class="text-4xl md:text-5xl font-bold">"Nos Cures Bien-être"</h1>
                    <p class="mt-4 text-lg text-emerald-100 max-w-2xl mx-auto">
                        "Des programmes personnalisés conçus par nos experts naturopathes "
                        "pour atteindre vos objectifs santé et bien-être."
                    </p>
                </div>
            </div>

            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12">
                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                    {move || cures_resource.get().map(|result| match result {
                        Ok(paginated) => {
                            if paginated.data.is_empty() {
                                view! {
                                    <EmptyState
                                        title="Aucune cure disponible"
                                        description="Nos cures seront bientôt disponibles."
                                        icon=Some("🌿".to_string())
                                    />
                                }.into_view()
                            } else {
                                view! {
                                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8">
                                        {paginated.data.into_iter().map(|cure| {
                                            let price: f64 = cure.price.parse().unwrap_or(0.0);
                                            view! {
                                                <div class="bg-white rounded-2xl shadow-sm overflow-hidden hover:shadow-xl transition-shadow">
                                                    // Image
                                                    <div class="aspect-video bg-gradient-to-br from-emerald-100 to-teal-100 flex items-center justify-center">
                                                        {if let Some(image_url) = &cure.image_url {
                                                            view! {
                                                                <img
                                                                    src=image_url.clone()
                                                                    alt=cure.name.clone()
                                                                    class="w-full h-full object-cover"
                                                                />
                                                            }.into_view()
                                                        } else {
                                                            view! {
                                                                <span class="text-6xl">"🌿"</span>
                                                            }.into_view()
                                                        }}
                                                    </div>

                                                    // Content
                                                    <div class="p-6">
                                                        // Badge
                                                        <div class="flex items-center space-x-2 mb-3">
                                                            <span class="bg-emerald-100 text-emerald-700 text-xs font-medium px-2 py-1 rounded-full">
                                                                {format!("{} jours", cure.duration_days)}
                                                            </span>
                                                            <span class="bg-gray-100 text-gray-700 text-xs font-medium px-2 py-1 rounded-full capitalize">
                                                                {cure.difficulty_level.clone()}
                                                            </span>
                                                        </div>

                                                        // Name
                                                        <h3 class="text-xl font-bold text-gray-900 mb-2">
                                                            {cure.name.clone()}
                                                        </h3>

                                                        // Description
                                                        <p class="text-gray-600 text-sm line-clamp-3 mb-4">
                                                            {cure.description.clone()}
                                                        </p>

                                                        // Price and CTA
                                                        <div class="flex items-center justify-between pt-4 border-t">
                                                            <span class="text-2xl font-bold text-emerald-600">
                                                                {format!("{:.2}€", price)}
                                                            </span>
                                                            <A
                                                                href=format!("/cures/{}", cure.slug)
                                                                class="px-4 py-2 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                                                            >
                                                                "Découvrir"
                                                            </A>
                                                        </div>
                                                    </div>
                                                </div>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </div>
                                }.into_view()
                            }
                        }
                        Err(e) => view! { <ErrorMessage message=e/> }.into_view()
                    })}
                </Suspense>
            </div>
        </div>
    }
}
