// @generated automatically by Diesel CLI.

diesel::table! {
    users (id) {
        id -> Uuid,
        email -> Varchar,
        password_hash -> Varchar,
        first_name -> Varchar,
        last_name -> Varchar,
        age -> Nullable<Int4>,
        gender -> Nullable<Varchar>,
        objectives -> Nullable<Jsonb>,
        phone -> Nullable<Varchar>,
        address -> Nullable<Text>,
        city -> Nullable<Varchar>,
        postal_code -> Nullable<Varchar>,
        country -> Nullable<Varchar>,
        newsletter_subscribed -> Bool,
        is_active -> Bool,
        is_staff -> Bool,
        is_superuser -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    user_profiles (id) {
        id -> Uuid,
        user_id -> Uuid,
        height_cm -> Nullable<Float8>,
        weight_kg -> Nullable<Float8>,
        allergies -> Nullable<Jsonb>,
        medical_conditions -> Nullable<Text>,
        preferences -> Nullable<Jsonb>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    categories (id) {
        id -> Uuid,
        name -> Varchar,
        slug -> Varchar,
        description -> Nullable<Text>,
        image_url -> Nullable<Varchar>,
        parent_id -> Nullable<Uuid>,
        is_active -> Bool,
        display_order -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    products (id) {
        id -> Uuid,
        name -> Varchar,
        slug -> Varchar,
        description -> Text,
        short_description -> Nullable<Text>,
        price -> Numeric,
        compare_at_price -> Nullable<Numeric>,
        cost_price -> Nullable<Numeric>,
        sku -> Nullable<Varchar>,
        barcode -> Nullable<Varchar>,
        quantity -> Int4,
        track_quantity -> Bool,
        allow_backorder -> Bool,
        weight_grams -> Nullable<Int4>,
        category_id -> Nullable<Uuid>,
        image_url -> Nullable<Varchar>,
        images -> Nullable<Jsonb>,
        tags -> Nullable<Jsonb>,
        meta_title -> Nullable<Varchar>,
        meta_description -> Nullable<Text>,
        is_active -> Bool,
        is_featured -> Bool,
        rating -> Nullable<Float8>,
        reviews_count -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    orders (id) {
        id -> Uuid,
        user_id -> Uuid,
        order_number -> Varchar,
        status -> Varchar,
        payment_status -> Varchar,
        subtotal -> Numeric,
        tax_amount -> Numeric,
        shipping_amount -> Numeric,
        discount_amount -> Numeric,
        total -> Numeric,
        currency -> Varchar,
        shipping_first_name -> Varchar,
        shipping_last_name -> Varchar,
        shipping_address -> Text,
        shipping_city -> Varchar,
        shipping_postal_code -> Varchar,
        shipping_country -> Varchar,
        shipping_phone -> Nullable<Varchar>,
        billing_same_as_shipping -> Bool,
        billing_first_name -> Nullable<Varchar>,
        billing_last_name -> Nullable<Varchar>,
        billing_address -> Nullable<Text>,
        billing_city -> Nullable<Varchar>,
        billing_postal_code -> Nullable<Varchar>,
        billing_country -> Nullable<Varchar>,
        stripe_payment_intent_id -> Nullable<Varchar>,
        notes -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    order_items (id) {
        id -> Uuid,
        order_id -> Uuid,
        product_id -> Uuid,
        product_name -> Varchar,
        product_sku -> Nullable<Varchar>,
        quantity -> Int4,
        unit_price -> Numeric,
        total_price -> Numeric,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    carts (id) {
        id -> Uuid,
        user_id -> Nullable<Uuid>,
        session_id -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    cart_items (id) {
        id -> Uuid,
        cart_id -> Uuid,
        product_id -> Uuid,
        quantity -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    reviews (id) {
        id -> Uuid,
        user_id -> Uuid,
        product_id -> Uuid,
        rating -> Int4,
        title -> Nullable<Varchar>,
        content -> Nullable<Text>,
        is_verified_purchase -> Bool,
        is_approved -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    cures (id) {
        id -> Uuid,
        name -> Varchar,
        slug -> Varchar,
        description -> Text,
        duration_days -> Int4,
        difficulty_level -> Varchar,
        objectives -> Jsonb,
        benefits -> Nullable<Jsonb>,
        image_url -> Nullable<Varchar>,
        price -> Numeric,
        is_active -> Bool,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    cure_products (id) {
        id -> Uuid,
        cure_id -> Uuid,
        product_id -> Uuid,
        day_number -> Int4,
        quantity -> Int4,
        instructions -> Nullable<Text>,
    }
}

diesel::table! {
    blog_posts (id) {
        id -> Uuid,
        title -> Varchar,
        slug -> Varchar,
        content -> Text,
        excerpt -> Nullable<Text>,
        author_id -> Uuid,
        image_url -> Nullable<Varchar>,
        tags -> Nullable<Jsonb>,
        is_published -> Bool,
        published_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

// Jointures
diesel::joinable!(user_profiles -> users (user_id));
diesel::joinable!(products -> categories (category_id));
diesel::joinable!(orders -> users (user_id));
diesel::joinable!(order_items -> orders (order_id));
diesel::joinable!(order_items -> products (product_id));
diesel::joinable!(carts -> users (user_id));
diesel::joinable!(cart_items -> carts (cart_id));
diesel::joinable!(cart_items -> products (product_id));
diesel::joinable!(reviews -> users (user_id));
diesel::joinable!(reviews -> products (product_id));
diesel::joinable!(cure_products -> cures (cure_id));
diesel::joinable!(cure_products -> products (product_id));
diesel::joinable!(blog_posts -> users (author_id));

diesel::allow_tables_to_appear_in_same_query!(
    users,
    user_profiles,
    categories,
    products,
    orders,
    order_items,
    carts,
    cart_items,
    reviews,
    cures,
    cure_products,
    blog_posts,
);
