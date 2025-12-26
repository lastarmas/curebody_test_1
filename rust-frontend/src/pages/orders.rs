use leptos::*;
use leptos_router::*;

use crate::api::ApiClient;
use crate::components::*;

fn get_status_badge(status: &str) -> (&'static str, &'static str) {
    match status {
        "pending" => ("En attente", "bg-yellow-100 text-yellow-800"),
        "confirmed" => ("Confirmée", "bg-blue-100 text-blue-800"),
        "processing" => ("En préparation", "bg-indigo-100 text-indigo-800"),
        "shipped" => ("Expédiée", "bg-purple-100 text-purple-800"),
        "delivered" => ("Livrée", "bg-green-100 text-green-800"),
        "cancelled" => ("Annulée", "bg-red-100 text-red-800"),
        _ => ("Inconnu", "bg-gray-100 text-gray-800"),
    }
}

#[component]
pub fn OrdersPage() -> impl IntoView {
    let orders_resource = create_resource(
        || (),
        |_| async move { ApiClient::get_orders(None).await },
    );

    view! {
        <div class="bg-gray-50 min-h-screen py-8">
            <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="flex items-center justify-between mb-8">
                    <h1 class="text-3xl font-bold text-gray-900">"Mes Commandes"</h1>
                    <A
                        href="/compte"
                        class="text-emerald-600 hover:underline"
                    >
                        "← Retour au compte"
                    </A>
                </div>

                <Suspense fallback=move || view! { <LoadingSpinner/> }>
                    {move || orders_resource.get().map(|result| match result {
                        Ok(paginated) => {
                            if paginated.data.is_empty() {
                                view! {
                                    <div class="bg-white rounded-2xl shadow-sm p-12 text-center">
                                        <div class="text-6xl mb-4">"📦"</div>
                                        <h2 class="text-xl font-semibold text-gray-900 mb-2">
                                            "Aucune commande"
                                        </h2>
                                        <p class="text-gray-600 mb-6">
                                            "Vous n'avez pas encore passé de commande"
                                        </p>
                                        <A
                                            href="/produits"
                                            class="inline-flex items-center px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                                        >
                                            "Découvrir nos produits"
                                        </A>
                                    </div>
                                }.into_view()
                            } else {
                                view! {
                                    <div class="space-y-4">
                                        {paginated.data.into_iter().map(|order| {
                                            let (status_label, status_class) = get_status_badge(&order.status);
                                            let total: f64 = order.total.parse().unwrap_or(0.0);

                                            view! {
                                                <div class="bg-white rounded-2xl shadow-sm overflow-hidden">
                                                    // Header
                                                    <div class="p-6 border-b flex items-center justify-between">
                                                        <div>
                                                            <div class="flex items-center space-x-3">
                                                                <span class="font-semibold text-gray-900">
                                                                    {order.order_number.clone()}
                                                                </span>
                                                                <span class=format!("px-2 py-1 text-xs font-medium rounded-full {}", status_class)>
                                                                    {status_label}
                                                                </span>
                                                            </div>
                                                            <p class="text-sm text-gray-500 mt-1">
                                                                {order.created_at.split('T').next().unwrap_or(&order.created_at).to_string()}
                                                            </p>
                                                        </div>
                                                        <div class="text-right">
                                                            <p class="font-semibold text-gray-900">
                                                                {format!("{:.2}€", total)}
                                                            </p>
                                                            <p class="text-sm text-gray-500">
                                                                {format!("{} article(s)", order.items.len())}
                                                            </p>
                                                        </div>
                                                    </div>

                                                    // Items
                                                    <div class="p-6">
                                                        <div class="space-y-3">
                                                            {order.items.iter().take(3).map(|item| {
                                                                let unit_price: f64 = item.unit_price.parse().unwrap_or(0.0);
                                                                view! {
                                                                    <div class="flex items-center">
                                                                        <div class="w-12 h-12 bg-gray-100 rounded-lg flex items-center justify-center flex-shrink-0">
                                                                            <span class="text-xl">"🌿"</span>
                                                                        </div>
                                                                        <div class="ml-4 flex-1">
                                                                            <p class="text-sm font-medium text-gray-900">
                                                                                {item.product_name.clone()}
                                                                            </p>
                                                                            <p class="text-sm text-gray-500">
                                                                                {format!("x{} - {:.2}€", item.quantity, unit_price)}
                                                                            </p>
                                                                        </div>
                                                                    </div>
                                                                }
                                                            }).collect::<Vec<_>>()}

                                                            {if order.items.len() > 3 {
                                                                view! {
                                                                    <p class="text-sm text-gray-500">
                                                                        {format!("+ {} autre(s) article(s)", order.items.len() - 3)}
                                                                    </p>
                                                                }.into_view()
                                                            } else {
                                                                view! {}.into_view()
                                                            }}
                                                        </div>

                                                        // Shipping address
                                                        <div class="mt-4 pt-4 border-t">
                                                            <p class="text-sm text-gray-500">"Adresse de livraison:"</p>
                                                            <p class="text-sm text-gray-700">
                                                                {format!("{} {}, {}, {} {}",
                                                                    order.shipping_address.first_name,
                                                                    order.shipping_address.last_name,
                                                                    order.shipping_address.address,
                                                                    order.shipping_address.postal_code,
                                                                    order.shipping_address.city
                                                                )}
                                                            </p>
                                                        </div>
                                                    </div>
                                                </div>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </div>
                                }.into_view()
                            }
                        }
                        Err(_) => view! {
                            <div class="bg-white rounded-2xl shadow-sm p-12 text-center">
                                <div class="text-6xl mb-4">"🔐"</div>
                                <h2 class="text-xl font-semibold text-gray-900 mb-2">
                                    "Connectez-vous"
                                </h2>
                                <p class="text-gray-600 mb-6">
                                    "Connectez-vous pour voir vos commandes"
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
