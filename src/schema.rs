// @generated automatically by Diesel CLI.

diesel::table! {
    url (id) {
        id -> Nullable<Integer>,
        short_url -> Text,
        long_url -> Text,
    }
}
