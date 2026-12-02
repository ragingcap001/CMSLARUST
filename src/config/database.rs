use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database.default = env
        .get("DB_CONNECTION")
        .unwrap_or_else(|| "mysql".to_owned());

    database
        .add_connection(
            "mysql",
            ConnectionConfig::new("mysql://root@127.0.0.1:3306/cmslarust"),
        )
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc"),
        )
        .apply_env(env);

    database
}
