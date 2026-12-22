// @generated automatically by Diesel CLI.

diesel::table! {
    admin_actions (id) {
        id -> Uuid,
        admin_id -> Nullable<Uuid>,
        #[max_length = 255]
        admin_mail -> Varchar,
        target_id -> Nullable<Uuid>,
        #[max_length = 255]
        target_mail -> Nullable<Varchar>,
        #[max_length = 50]
        action -> Varchar,
        message -> Nullable<Text>,
        created_at -> Timestamptz,
        #[max_length = 255]
        target_service -> Nullable<Varchar>,
    }
}

diesel::table! {
    disabled_services (name) {
        #[max_length = 255]
        name -> Varchar,
        disabled_by -> Nullable<Uuid>,
        message -> Text,
        disabled_at -> Timestamptz,
    }
}

diesel::table! {
    oauth_connections (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        provider -> Varchar,
        provider_user_id -> Text,
        access_token -> Text,
        refresh_token -> Nullable<Text>,
        expires_at -> Timestamptz,
        metadata -> Jsonb,
    }
}

diesel::table! {
    page_setups (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        config -> Jsonb,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    refresh_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        token_hash -> Text,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        admin_level -> Bool,
        active -> Bool,
        #[max_length = 255]
        mail -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        password_hash -> Text,
        created_at -> Timestamptz,
    }
}

diesel::joinable!(disabled_services -> users (disabled_by));
diesel::joinable!(oauth_connections -> users (user_id));
diesel::joinable!(page_setups -> users (user_id));
diesel::joinable!(refresh_tokens -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    admin_actions,
    disabled_services,
    oauth_connections,
    page_setups,
    refresh_tokens,
    users,
);
