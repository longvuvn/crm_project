use std::env;

// all the settings our server needs, this is going to be read once at startup new*


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Config{
    pub database_url: String,
    pub jwt_secret: String,
    pub port : u16,
    pub admin_name: String,
    pub admin_email: String,
    pub admin_password: String,
    pub static_dir: Option<String>
}


// functions that belong to config
impl Config{
    pub fn from_env() -> Self{
        Self {
            database_url: required("DATABASE_URL"),
            jwt_secret: required("JWT_SECRET"),
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            admin_name: env::var("ADMIN_NAME")
                .unwrap_or_else(|_| "Admin".into()),
            admin_email: env::var("ADMIN_EMAIL")
                .unwrap_or_else(|_| "admin@gmail.com".into()),
            admin_password: env::var("ADMIN_PASSWORD")
                .unwrap_or_else(|_| "admin123".into()),
            static_dir: env::var("STATIC_DIR")
                .ok()
                .filter(|d| !d.is_empty()),
        }
    }
}

fn required(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{} is required", name))
}