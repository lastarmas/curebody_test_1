use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

#[component]
pub fn CartPage() -> impl IntoView {
    let (refresh_trigger, set_refresh_trigger) = create_signal(0u32);

    let cart_resource = create_resource(
        move || refresh_trigger.get(),
        |_| async move { ApiClient::get_cart().await },
    );

    let refresh_cart = Callback::new(move |_: ()| {
        set_refresh_trigger.update(|v| *v += 1);
    });

    view! {
        <div class="bg-gray-50 min-h-screen py-8">
            <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
                <h1 class="text-3xl font-bold text-gray-900 mb-8">"Mon Panier"</h1>

                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                    {move || cart_resource.get().map(|result| match result {
                        Ok(cart) => {
                            if cart.items.is_empty() {
                                view! {
                                    <div class="bg-white rounded-2xl shadow-sm p-12 text-center">
                                        <div class="text-6xl mb-4">"🛒"</div>
                                        <h2 class="text-xl font-semibold text-gray-900 mb-2">
                                            "Votre panier est vide"
                                        </h2>
                                        <p class="text-gray-600 mb-6">
                                            "Découvrez nos produits et commencez vos achats"
                                        </p>
                                        <A
                                            href="/produits"
                                            class="inline-flex items-center px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                                        >
                                            "Voir les produits"
                                        </A>
                                    </div>
                                }.into_view()
                            } else {
                                let subtotal: f64 = cart.subtotal.parse().unwrap_or(0.0);
                                let shipping = if subtotal >= 50.0 { 0.0 } else { 5.0 };
                                let total = subtotal + shipping;

                                view! {
                                    <div class="grid lg:grid-cols-3 gap-8">
                                        // Cart Items
                                        <div class="lg:col-span-2">
                                            <div class="bg-white rounded-2xl shadow-sm p-6">
                                                <div class="flex items-center justify-between mb-6">
                                                    <h2 class="text-lg font-semibold text-gray-900">
                                                        {format!("{} article(s)", cart.items_count)}
                                                    </h2>
                                                </div>

                                                <div class="divide-y">
                                                    {cart.items.into_iter().map(|item| {
                                                        view! {
                                                            <CartItemRow item=item on_update=refresh_cart />
                                                        }
                                                    }).collect::<Vec<_>>()}
                                                </div>
                                            </div>
                                        </div>

                                        // Order Summary
                                        <div>
                                            <div class="bg-white rounded-2xl shadow-sm p-6 sticky top-24">
                                                <h2 class="text-lg font-semibold text-gray-900 mb-6">
                                                    "Résumé de la commande"
                                                </h2>

                                                <div class="space-y-4 text-sm">
                                                    <div class="flex justify-between">
                                                        <span class="text-gray-600">"Sous-total"</span>
                                                        <span class="font-medium">{format!("{:.2}€", subtotal)}</span>
                                                    </div>
                                                    <div class="flex justify-between">
                                                        <span class="text-gray-600">"Livraison"</span>
                                                        {if shipping == 0.0 {
                                                            view! {
                                                                <span class="font-medium text-emerald-600">"Gratuite"</span>
                                                            }.into_view()
                                                        } else {
                                                            view! {
                                                                <span class="font-medium">{format!("{:.2}€", shipping)}</span>
                                                            }.into_view()
                                                        }}
                                                    </div>

                                                    {if shipping > 0.0 {
                                                        let remaining = 50.0 - subtotal;
                                                        view! {
                                                            <div class="bg-emerald-50 p-3 rounded-lg">
                                                                <p class="text-sm text-emerald-700">
                                                                    {format!("Plus que {:.2}€ pour la livraison gratuite !", remaining)}
                                                                </p>
                                                            </div>
                                                        }.into_view()
                                                    } else {
                                                        view! {}.into_view()
                                                    }}

                                                    <hr class="my-4"/>

                                                    <div class="flex justify-between text-lg font-bold">
                                                        <span>"Total"</span>
                                                        <span class="text-emerald-600">{format!("{:.2}€", total)}</span>
                                                    </div>
                                                </div>

                                                <button class="w-full mt-6 px-6 py-3 bg-emerald-600 text-white font-semibold rounded-lg hover:bg-emerald-700 transition-colors">
                                                    "Passer la commande"
                                                </button>

                                                <A
                                                    href="/produits"
                                                    class="block text-center mt-4 text-emerald-600 hover:underline"
                                                >
                                                    "Continuer mes achats"
                                                </A>
                                            </div>
                                        </div>
                                    </div>
                                }.into_view()
                            }
                        }
                        Err(e) => {
                            if e.contains("Unauthorized") || e.contains("Non autorisé") {
                                view! {
                                    <div class="bg-white rounded-2xl shadow-sm p-12 text-center">
                                        <div class="text-6xl mb-4">"🔐"</div>
                                        <h2 class="text-xl font-semibold text-gray-900 mb-2">
                                            "Connectez-vous"
                                        </h2>
                                        <p class="text-gray-600 mb-6">
                                            "Connectez-vous pour accéder à votre panier"
                                        </p>
                                        <A
                                            href="/connexion"
                                            class="inline-flex items-center px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                                        >
                                            "Se connecter"
                                        </A>
                                    </div>
                                }.into_view()
                            } else {
                                view! { <ErrorMessage message=e/> }.into_view()
                            }
                        }
                    })}
                </Suspense>
            </div>
        </div>
    }
}
