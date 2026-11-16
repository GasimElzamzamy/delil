use serde::{Deserialize, Serialize};
use std::sync::Arc;
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};
use tauri::{Manager, State};

pub struct AppState {
    pub db: Arc<Surreal<Db>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityNode {
    pub id: Option<String>,
    pub name: String,
    pub entity_type: String,
    pub location: Option<String>,
}

#[tauri::command]
async fn create_entity(
    state: State<'_, AppState>,
    name: String,
    entity_type: String,
    location: Option<String>,
) -> Result<EntityNode, String> {
    println!(" [Rust] Creating Entity: {} ({})", name, entity_type);

    // Cast 'id' to string using type::string(id) so serde deserializes it cleanly into String
    let sql = "CREATE ONLY entity SET name = $name, entity_type = $entity_type, location = $location RETURN type::string(id) AS id, name, entity_type, location;";

    let result: Result<Option<EntityNode>, _> = state
        .db
        .query(sql)
        .bind(("name", name))
        .bind(("entity_type", entity_type))
        .bind(("location", location))
        .await
        .map_err(|e| e.to_string())?
        .take(0);

    match result {
        Ok(Some(node)) => {
            println!(" [Rust] Successfully saved node: {:?}", node);
            Ok(node)
        }
        Ok(None) => Err("Database returned empty result".into()),
        Err(e) => {
            println!(" [Rust] Deserialization error: {}", e);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
async fn fetch_all_entities(state: State<'_, AppState>) -> Result<Vec<EntityNode>, String> {
    println!(" [Rust] Fetching all entities...");

    // Cast 'id' to string for all fetched records
    let sql = "SELECT type::string(id) AS id, name, entity_type, location FROM entity;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;

    let entities: Vec<EntityNode> = response.take(0).map_err(|e| e.to_string())?;
    println!(" [Rust] Fetched {} entities", entities.len());
    Ok(entities)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async move {
                let db = Surreal::new::<SurrealKv>("../.delil.db")
                    .await
                    .expect("Failed to start SurrealDB engine");

                db.use_ns("delil_ns")
                    .use_db("delil_db")
                    .await
                    .expect("Failed to set namespace/database");

                handle.manage(AppState { db: Arc::new(db) });
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![create_entity, fetch_all_entities])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
