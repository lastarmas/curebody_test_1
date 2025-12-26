pub mod api;
pub mod components;
pub mod pages;

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

use pages::*;
use components::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/style/main.css"/>
        <Title text="Curebidy - Bien-être & Cures Naturelles"/>
        <Meta name="description" content="Découvrez nos cures bien-être naturelles pour détox, beauté, immunité et minceur."/>
        <Meta name="viewport" content="width=device-width, initial-scale=1.0"/>

        <Router>
            <Header/>
            <main class="min-h-screen">
                <Routes>
                    <Route path="/" view=HomePage/>
                    <Route path="/produits" view=ProductsPage/>
                    <Route path="/produits/:slug" view=ProductDetailPage/>
                    <Route path="/categories/:slug" view=CategoryPage/>
                    <Route path="/cures" view=CuresPage/>
                    <Route path="/cures/:slug" view=CureDetailPage/>
                    <Route path="/panier" view=CartPage/>
                    <Route path="/connexion" view=LoginPage/>
                    <Route path="/inscription" view=RegisterPage/>
                    <Route path="/compte" view=AccountPage/>
                    <Route path="/commandes" view=OrdersPage/>
                    <Route path="/*any" view=NotFoundPage/>
                </Routes>
            </main>
            <Footer/>
        </Router>
    }
}
