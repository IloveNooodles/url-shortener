// @generated automatically by Diesel CLI.

diesel::table! {
    shortener (id) {
        id -> Integer,
        short_url -> Text,
        long_url -> Text,
        click -> Integer,
        title -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}
