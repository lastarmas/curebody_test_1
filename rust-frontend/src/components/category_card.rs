use leptos::*;
use leptos_router::*;

use crate::api::types::Category;

fn get_category_emoji(slug: &str) -> &'static str {
    match slug {
        "detox" => "🍃",
        "beaute" => "✨",
        "immunite" => "🛡️",
        "minceur" => "🎯",
        "bien-etre" => "🧘",
        "soins" => "💆",
        _ => "🌿",
    }
}

fn get_category_color(slug: &str) -> &'static str {
    match slug {
        "detox" => "from-green-400 to-emerald-500",
        "beaute" => "from-pink-400 to-rose-500",
        "immunite" => "from-blue-400 to-indigo-500",
        "minceur" => "from-orange-400 to-amber-500",
        "bien-etre" => "from-purple-400 to-violet-500",
        "soins" => "from-teal-400 to-cyan-500",
        _ => "from-gray-400 to-gray-500",
    }
}

#[component]
pub fn CategoryCard(category: Category) -> impl IntoView {
    let emoji = get_category_emoji(&category.slug);
    let gradient = get_category_color(&category.slug);

    view! {
        <A
            href=format!("/categories/{}", category.slug)
            class="group relative overflow-hidden rounded-2xl aspect-square"
        >
            // Background gradient
            <div class=format!("absolute inset-0 bg-gradient-to-br {} opacity-90 group-hover:opacity-100 transition-opacity", gradient)></div>

            // Pattern overlay
            <div class="absolute inset-0 opacity-10">
                <div class="w-full h-full" style="background-image: url(\"data:image/svg+xml,%3Csvg width='60' height='60' viewBox='0 0 60 60' xmlns='http://www.w3.org/2000/svg'%3E%3Cg fill='none' fill-rule='evenodd'%3E%3Cg fill='%23ffffff' fill-opacity='0.4'%3E%3Cpath d='M36 34v-4h-2v4h-4v2h4v4h2v-4h4v-2h-4zm0-30V0h-2v4h-4v2h4v4h2V6h4V4h-4zM6 34v-4H4v4H0v2h4v4h2v-4h4v-2H6zM6 4V0H4v4H0v2h4v4h2V6h4V4H6z'/%3E%3C/g%3E%3C/g%3E%3C/svg%3E\")"></div>
            </div>

            // Content
            <div class="relative h-full flex flex-col items-center justify-center p-6 text-white">
                <span class="text-5xl mb-4 group-hover:scale-110 transition-transform duration-300">
                    {emoji}
                </span>
                <h3 class="text-xl font-bold text-center">
                    {category.name.clone()}
                </h3>
                {if let Some(description) = &category.description {
                    view! {
                        <p class="mt-2 text-sm text-white/80 text-center line-clamp-2">
                            {description.clone()}
                        </p>
                    }.into_view()
                } else {
                    view! {}.into_view()
                }}
                <span class="mt-4 inline-flex items-center text-sm font-medium group-hover:underline">
                    "Découvrir"
                    <svg class="w-4 h-4 ml-1 group-hover:translate-x-1 transition-transform" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
                    </svg>
                </span>
            </div>
        </A>
    }
}

#[component]
pub fn CategoryCardSimple(
    name: String,
    slug: String,
    description: Option<String>,
) -> impl IntoView {
    let category = Category {
        id: uuid::Uuid::new_v4(),
        name,
        slug,
        description,
        image_url: None,
        is_active: true,
    };
    view! { <CategoryCard category=category /> }
}
