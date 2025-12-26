use leptos::*;

#[component]
pub fn LoadingSpinner() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-8">
            <div class="animate-spin rounded-full h-12 w-12 border-4 border-emerald-200 border-t-emerald-600"></div>
        </div>
    }
}

#[component]
pub fn LoadingPage() -> impl IntoView {
    view! {
        <div class="min-h-screen flex items-center justify-center">
            <div class="text-center">
                <div class="animate-spin rounded-full h-16 w-16 border-4 border-emerald-200 border-t-emerald-600 mx-auto mb-4"></div>
                <p class="text-gray-600">"Chargement..."</p>
            </div>
        </div>
    }
}

#[component]
pub fn LoadingProductsGrid() -> impl IntoView {
    view! {
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
            {(0..8).map(|_| view! {
                <div class="bg-white rounded-2xl shadow-sm overflow-hidden animate-pulse">
                    <div class="aspect-square bg-gray-200"></div>
                    <div class="p-4 space-y-3">
                        <div class="h-4 bg-gray-200 rounded w-1/4"></div>
                        <div class="h-5 bg-gray-200 rounded w-3/4"></div>
                        <div class="h-4 bg-gray-200 rounded w-1/2"></div>
                        <div class="h-6 bg-gray-200 rounded w-1/3"></div>
                    </div>
                </div>
            }).collect::<Vec<_>>()}
        </div>
    }
}

#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(optional)] icon: Option<String>,
) -> impl IntoView {
    view! {
        <div class="text-center py-12">
            <div class="text-6xl mb-4">
                {icon.unwrap_or_else(|| "📦".to_string())}
            </div>
            <h3 class="text-xl font-semibold text-gray-900 mb-2">
                {title}
            </h3>
            <p class="text-gray-600 max-w-md mx-auto">
                {description}
            </p>
        </div>
    }
}

#[component]
pub fn ErrorMessage(#[prop(into)] message: String) -> impl IntoView {
    view! {
        <div class="bg-red-50 border border-red-200 rounded-lg p-4">
            <div class="flex items-center">
                <svg class="w-5 h-5 text-red-500 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <span class="text-red-700">{message}</span>
            </div>
        </div>
    }
}
