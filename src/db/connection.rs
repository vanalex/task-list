use surrealdb::{
    Surreal,
    engine::remote::ws::{Client, Ws},
    opt::auth::Root,
};

pub async fn connect_db() -> Result<Surreal<Client>, surrealdb::Error> {
    let url = env_or_default("SURREALDB_URL", "127.0.0.1:8000");
    let namespace = env_or_default("SURREALDB_NS", "main");
    let database = env_or_default("SURREALDB_DB", "main");
    let username = env_or_default("SURREALDB_USER", "root");
    let password = env_or_default("SURREALDB_PASS", "root");

    let db = Surreal::new::<Ws>(url).await?;
    db.signin(Root { username, password }).await?;
    db.use_ns(&namespace).use_db(&database).await?;

    Ok(db)
}

fn env_or_default(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}
