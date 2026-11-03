pub const BACKEND_URL: &str = match option_env!("BACKEND_BASE_URL") {
    Some(value) => value,
    None => "http://localhost:3001",
};

pub const FRONTEND_BASE_URL: &str = match option_env!("FRONTEND_BASE_URL") {
    Some(value) => value,
    None => "http://localhost:3000",
};
