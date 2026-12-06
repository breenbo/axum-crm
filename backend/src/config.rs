use std::env;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub admin_name: String,
    pub admin_password: String,
    pub admin_email: String,
    pub static_dir: Option<String>,
}

impl Config {
    pub fn new() -> Self {
        Self {
            database_url: require("database_url"),
            jwt_secret: require("jwt_secret"),
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(3000),
            admin_name: require("admin_name"),
            admin_password: require("admin_password"),
            admin_email: require("admin_email"),
            static_dir: env::var("STATIC_DIR").ok().filter(|d| !d.is_empty()),
        }
    }
}

fn require(name: &str) -> String {
    env::var(name.to_uppercase()).expect("{name} is required")
}
