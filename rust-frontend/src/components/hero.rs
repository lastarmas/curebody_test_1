use leptos::*;
use leptos_router::*;

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <section class="relative bg-gradient-to-br from-emerald-50 via-white to-teal-50 overflow-hidden">
            // Decorative elements
            <div class="absolute inset-0 overflow-hidden">
                <div class="absolute -top-40 -right-40 w-80 h-80 bg-emerald-200 rounded-full opacity-20 blur-3xl"></div>
                <div class="absolute -bottom-40 -left-40 w-80 h-80 bg-teal-200 rounded-full opacity-20 blur-3xl"></div>
            </div>

            <div class="relative max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-20 lg:py-32">
                <div class="grid lg:grid-cols-2 gap-12 items-center">
                    // Text content
                    <div class="text-center lg:text-left">
                        <span class="inline-block px-4 py-2 bg-emerald-100 text-emerald-700 rounded-full text-sm font-medium mb-6">
                            "Nouveau: Cure Détox Printemps"
                        </span>
                        <h1 class="text-4xl md:text-5xl lg:text-6xl font-bold text-gray-900 mb-6 leading-tight">
                            "Révélez votre "
                            <span class="text-transparent bg-clip-text bg-gradient-to-r from-emerald-600 to-teal-500">
                                "bien-être"
                            </span>
                            " naturel"
                        </h1>
                        <p class="text-lg md:text-xl text-gray-600 mb-8 max-w-xl mx-auto lg:mx-0">
                            "Découvrez nos cures personnalisées pour détoxifier votre corps, "
                            "renforcer votre immunité et révéler votre beauté naturelle."
                        </p>
                        <div class="flex flex-col sm:flex-row gap-4 justify-center lg:justify-start">
                            <A
                                href="/cures"
                                class="px-8 py-4 bg-emerald-600 text-white rounded-xl font-semibold hover:bg-emerald-700 transition-all duration-300 shadow-lg shadow-emerald-500/30 hover:shadow-xl hover:shadow-emerald-500/40 transform hover:-translate-y-0.5"
                            >
                                "Découvrir nos cures"
                            </A>
                            <A
                                href="/produits"
                                class="px-8 py-4 bg-white text-emerald-600 rounded-xl font-semibold border-2 border-emerald-600 hover:bg-emerald-50 transition-all duration-300"
                            >
                                "Voir les produits"
                            </A>
                        </div>

                        // Stats
                        <div class="mt-12 grid grid-cols-3 gap-8">
                            <div class="text-center lg:text-left">
                                <p class="text-3xl font-bold text-emerald-600">"10k+"</p>
                                <p class="text-gray-600">"Clients satisfaits"</p>
                            </div>
                            <div class="text-center lg:text-left">
                                <p class="text-3xl font-bold text-emerald-600">"100%"</p>
                                <p class="text-gray-600">"Naturel"</p>
                            </div>
                            <div class="text-center lg:text-left">
                                <p class="text-3xl font-bold text-emerald-600">"50+"</p>
                                <p class="text-gray-600">"Produits bio"</p>
                            </div>
                        </div>
                    </div>

                    // Image
                    <div class="relative">
                        <div class="relative z-10">
                            <div class="w-full h-96 lg:h-[500px] bg-gradient-to-br from-emerald-100 to-teal-100 rounded-3xl flex items-center justify-center">
                                <div class="text-center p-8">
                                    <div class="w-32 h-32 mx-auto mb-4 bg-emerald-200 rounded-full flex items-center justify-center">
                                        <svg class="w-16 h-16 text-emerald-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 3v4M3 5h4M6 17v4m-2-2h4m5-16l2.286 6.857L21 12l-5.714 2.143L13 21l-2.286-6.857L5 12l5.714-2.143L13 3z" />
                                        </svg>
                                    </div>
                                    <p class="text-emerald-700 font-medium">"Cures naturelles"</p>
                                    <p class="text-emerald-600 text-sm">"Pour votre bien-être"</p>
                                </div>
                            </div>
                        </div>
                        // Floating cards
                        <div class="absolute -bottom-4 -left-4 bg-white rounded-2xl shadow-xl p-4 z-20">
                            <div class="flex items-center space-x-3">
                                <div class="w-12 h-12 bg-emerald-100 rounded-full flex items-center justify-center">
                                    <span class="text-2xl">"🌿"</span>
                                </div>
                                <div>
                                    <p class="font-semibold text-gray-900">"Cure Détox"</p>
                                    <p class="text-emerald-600 text-sm">"À partir de 49€"</p>
                                </div>
                            </div>
                        </div>
                        <div class="absolute -top-4 -right-4 bg-white rounded-2xl shadow-xl p-4 z-20">
                            <div class="flex items-center space-x-2">
                                <span class="text-yellow-400">"★★★★★"</span>
                                <span class="text-gray-600 text-sm">"4.9/5"</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
