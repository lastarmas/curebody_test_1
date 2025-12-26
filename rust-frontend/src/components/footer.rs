use leptos::*;
use leptos_router::*;

use super::icons::LeafIcon;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-gray-900 text-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12">
                <div class="grid grid-cols-1 md:grid-cols-4 gap-8">
                    // Logo et description
                    <div class="col-span-1 md:col-span-2">
                        <div class="flex items-center space-x-2 mb-4">
                            <span class="text-emerald-400">
                                <LeafIcon/>
                            </span>
                            <span class="text-2xl font-bold">"Curebidy"</span>
                        </div>
                        <p class="text-gray-400 mb-4">
                            "Découvrez nos cures bien-être naturelles pour détox, beauté, immunité et minceur. "
                            "Des produits de qualité pour prendre soin de vous au quotidien."
                        </p>
                        <div class="flex space-x-4">
                            <a href="#" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                <svg class="h-6 w-6" fill="currentColor" viewBox="0 0 24 24">
                                    <path d="M24 4.557c-.883.392-1.832.656-2.828.775 1.017-.609 1.798-1.574 2.165-2.724-.951.564-2.005.974-3.127 1.195-.897-.957-2.178-1.555-3.594-1.555-3.179 0-5.515 2.966-4.797 6.045-4.091-.205-7.719-2.165-10.148-5.144-1.29 2.213-.669 5.108 1.523 6.574-.806-.026-1.566-.247-2.229-.616-.054 2.281 1.581 4.415 3.949 4.89-.693.188-1.452.232-2.224.084.626 1.956 2.444 3.379 4.6 3.419-2.07 1.623-4.678 2.348-7.29 2.04 2.179 1.397 4.768 2.212 7.548 2.212 9.142 0 14.307-7.721 13.995-14.646.962-.695 1.797-1.562 2.457-2.549z"/>
                                </svg>
                            </a>
                            <a href="#" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                <svg class="h-6 w-6" fill="currentColor" viewBox="0 0 24 24">
                                    <path d="M12.017 0C5.396 0 .029 5.367.029 11.987c0 5.079 3.158 9.417 7.618 11.162-.105-.949-.199-2.403.041-3.439.219-.937 1.406-5.957 1.406-5.957s-.359-.72-.359-1.781c0-1.663.967-2.911 2.168-2.911 1.024 0 1.518.769 1.518 1.688 0 1.029-.653 2.567-.992 3.992-.285 1.193.6 2.165 1.775 2.165 2.128 0 3.768-2.245 3.768-5.487 0-2.861-2.063-4.869-5.008-4.869-3.41 0-5.409 2.562-5.409 5.199 0 1.033.394 2.143.889 2.741.099.12.112.225.085.345-.09.375-.293 1.199-.334 1.363-.053.225-.172.271-.401.165-1.495-.69-2.433-2.878-2.433-4.646 0-3.776 2.748-7.252 7.92-7.252 4.158 0 7.392 2.967 7.392 6.923 0 4.135-2.607 7.462-6.233 7.462-1.214 0-2.354-.629-2.758-1.379l-.749 2.848c-.269 1.045-1.004 2.352-1.498 3.146 1.123.345 2.306.535 3.55.535 6.607 0 11.985-5.365 11.985-11.987C23.97 5.39 18.592.026 11.985.026L12.017 0z"/>
                                </svg>
                            </a>
                            <a href="#" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                <svg class="h-6 w-6" fill="currentColor" viewBox="0 0 24 24">
                                    <path d="M12 2.163c3.204 0 3.584.012 4.85.07 3.252.148 4.771 1.691 4.919 4.919.058 1.265.069 1.645.069 4.849 0 3.205-.012 3.584-.069 4.849-.149 3.225-1.664 4.771-4.919 4.919-1.266.058-1.644.07-4.85.07-3.204 0-3.584-.012-4.849-.07-3.26-.149-4.771-1.699-4.919-4.92-.058-1.265-.07-1.644-.07-4.849 0-3.204.013-3.583.07-4.849.149-3.227 1.664-4.771 4.919-4.919 1.266-.057 1.645-.069 4.849-.069zM12 0C8.741 0 8.333.014 7.053.072 2.695.272.273 2.69.073 7.052.014 8.333 0 8.741 0 12c0 3.259.014 3.668.072 4.948.2 4.358 2.618 6.78 6.98 6.98C8.333 23.986 8.741 24 12 24c3.259 0 3.668-.014 4.948-.072 4.354-.2 6.782-2.618 6.979-6.98.059-1.28.073-1.689.073-4.948 0-3.259-.014-3.667-.072-4.947-.196-4.354-2.617-6.78-6.979-6.98C15.668.014 15.259 0 12 0zm0 5.838a6.162 6.162 0 100 12.324 6.162 6.162 0 000-12.324zM12 16a4 4 0 110-8 4 4 0 010 8zm6.406-11.845a1.44 1.44 0 100 2.881 1.44 1.44 0 000-2.881z"/>
                                </svg>
                            </a>
                        </div>
                    </div>

                    // Liens rapides
                    <div>
                        <h3 class="text-lg font-semibold mb-4">"Liens Rapides"</h3>
                        <ul class="space-y-2">
                            <li>
                                <A href="/produits" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                    "Tous les produits"
                                </A>
                            </li>
                            <li>
                                <A href="/cures" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                    "Nos Cures"
                                </A>
                            </li>
                            <li>
                                <A href="/categories/detox" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                    "Détox"
                                </A>
                            </li>
                            <li>
                                <A href="/categories/beaute" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                    "Beauté"
                                </A>
                            </li>
                            <li>
                                <A href="/categories/immunite" class="text-gray-400 hover:text-emerald-400 transition-colors">
                                    "Immunité"
                                </A>
                            </li>
                        </ul>
                    </div>

                    // Contact
                    <div>
                        <h3 class="text-lg font-semibold mb-4">"Contact"</h3>
                        <ul class="space-y-2 text-gray-400">
                            <li>"contact@curebidy.com"</li>
                            <li>"01 23 45 67 89"</li>
                            <li>"Paris, France"</li>
                        </ul>
                        <div class="mt-4">
                            <h4 class="font-medium mb-2">"Newsletter"</h4>
                            <form class="flex">
                                <input
                                    type="email"
                                    placeholder="Votre email"
                                    class="flex-1 px-3 py-2 bg-gray-800 text-white rounded-l-lg focus:outline-none focus:ring-2 focus:ring-emerald-500"
                                />
                                <button
                                    type="submit"
                                    class="px-4 py-2 bg-emerald-600 text-white rounded-r-lg hover:bg-emerald-700 transition-colors"
                                >
                                    "OK"
                                </button>
                            </form>
                        </div>
                    </div>
                </div>

                // Copyright
                <div class="mt-8 pt-8 border-t border-gray-800 text-center text-gray-400">
                    <p>"© 2024 Curebidy. Tous droits réservés."</p>
                </div>
            </div>
        </footer>
    }
}
