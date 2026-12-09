mod api;
mod error;
mod feature;
mod health;
mod migration;
mod project;
mod sprint;
mod task;
mod user_story;
mod validation_point;

use sea_orm::Database;
use sea_orm_migration::MigratorTrait;

/// Connects to the database, runs the migrations, then serves the API on port 8080.
#[tokio::main]
async fn main() {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is missing");
    let db = Database::connect(&database_url)
        .await
        .expect("cannot connect to the database");
    migration::Migrator::up(&db, None)
        .await
        .expect("migrations failed");

    let (app, _doc) = api::build();
    let app = app.with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
