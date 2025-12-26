use leptos::*;
use uuid::Uuid;

use crate::api::{ApiClient, types::CartItem as CartItemType};
use super::icons::{MinusIcon, PlusIcon, TrashIcon};

#[component]
pub fn CartItemRow(
    item: CartItemType,
    #[prop(into)] on_update: Callback<()>,
) -> impl IntoView {
    let (quantity, set_quantity) = create_signal(item.quantity);
    let (is_loading, set_loading) = create_signal(false);

    let item_id = item.id;
    let price: f64 = item.price.parse().unwrap_or(0.0);

    let update_quantity = move |new_qty: i32| {
        if new_qty < 1 {
            return;
        }
        set_loading.set(true);
        set_quantity.set(new_qty);

        spawn_local(async move {
            match ApiClient::update_cart_item(item_id, new_qty).await {
                Ok(_) => {
                    on_update.call(());
                }
                Err(e) => {
                    log::error!("Failed to update cart: {}", e);
                }
            }
            set_loading.set(false);
        });
    };

    let remove_item = move |_| {
        set_loading.set(true);
        spawn_local(async move {
            match ApiClient::remove_from_cart(item_id).await {
                Ok(_) => {
                    on_update.call(());
                }
                Err(e) => {
                    log::error!("Failed to remove item: {}", e);
                }
            }
            set_loading.set(false);
        });
    };

    view! {
        <div class="flex items-center py-4 border-b border-gray-200">
            // Image
            <div class="flex-shrink-0 w-20 h-20 bg-gray-100 rounded-lg overflow-hidden">
                {if let Some(image_url) = &item.product_image {
                    view! {
                        <img
                            src=image_url.clone()
                            alt=item.product_name.clone()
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

            // Details
            <div class="flex-1 ml-4">
                <h3 class="text-sm font-medium text-gray-900">
                    {item.product_name.clone()}
                </h3>
                <p class="mt-1 text-sm text-emerald-600">
                    {format!("{:.2}€", price)}
                </p>
            </div>

            // Quantity controls
            <div class="flex items-center space-x-2">
                <button
                    on:click=move |_| update_quantity(quantity.get() - 1)
                    disabled=move || is_loading.get() || quantity.get() <= 1
                    class="p-1 rounded-full hover:bg-gray-100 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                    <MinusIcon/>
                </button>
                <span class="w-8 text-center font-medium">
                    {move || quantity.get()}
                </span>
                <button
                    on:click=move |_| update_quantity(quantity.get() + 1)
                    disabled=move || is_loading.get()
                    class="p-1 rounded-full hover:bg-gray-100 disabled:opacity-50"
                >
                    <PlusIcon/>
                </button>
            </div>

            // Total
            <div class="ml-4 text-right">
                <p class="text-sm font-medium text-gray-900">
                    {move || format!("{:.2}€", price * quantity.get() as f64)}
                </p>
            </div>

            // Remove button
            <button
                on:click=remove_item
                disabled=move || is_loading.get()
                class="ml-4 p-2 text-gray-400 hover:text-red-500 transition-colors disabled:opacity-50"
            >
                <TrashIcon/>
            </button>
        </div>
    }
}
