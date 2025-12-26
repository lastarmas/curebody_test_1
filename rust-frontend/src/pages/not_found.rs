use leptos::*;
use leptos_router::*;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <div class="min-h-screen bg-gray-50 flex items-center justify-center px-4">
            <div class="text-center">
                <div class="text-9xl font-bold text-emerald-600 mb-4">"404"</div>
                <h1 class="text-3xl font-bold text-gray-900 mb-4">
                    "Page non trouvée"
                </h1>
                <p class="text-gray-600 mb-8 max-w-md">
                    "Désolé, la page que vous recherchez n'existe pas ou a été déplacée."
                </p>
                <div class="flex flex-col sm:flex-row gap-4 justify-center">
                    <A
                        href="/"
                        class="px-6 py-3 bg-emerald-600 text-white rounded-lg hover:bg-emerald-700 transition-colors"
                    >
                        "Retour à l'accueil"
                    </A>
                    <A
                        href="/produits"
                        class="px-6 py-3 bg-white text-emerald-600 border border-emerald-600 rounded-lg hover:bg-emerald-50 transition-colors"
                    >
                        "Voir les produits"
                    </A>
                </div>
            </div>
        </div>
    }
}
