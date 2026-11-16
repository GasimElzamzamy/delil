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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonNode {
    pub id: Option<String>,
    pub name: String,
    pub role: String,
    pub email: Option<String>,
}

#[tauri::command]
async fn create_entity(
    state: State<'_, AppState>,
    name: String,
    entity_type: String,
    location: Option<String>,
) -> Result<EntityNode, String> {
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
        Ok(Some(node)) => Ok(node),
        Ok(None) => Err("Failed to create entity node".into()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
async fn fetch_all_entities(state: State<'_, AppState>) -> Result<Vec<EntityNode>, String> {
    let sql = "SELECT type::string(id) AS id, name, entity_type, location FROM entity;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;
    let entities: Vec<EntityNode> = response.take(0).map_err(|e| e.to_string())?;
    Ok(entities)
}

#[tauri::command]
async fn create_person(
    state: State<'_, AppState>,
    name: String,
    role: String,
    email: Option<String>,
) -> Result<PersonNode, String> {
    let sql = "CREATE ONLY person SET name = $name, role = $role, email = $email RETURN type::string(id) AS id, name, role, email;";
    let result: Result<Option<PersonNode>, _> = state
        .db
        .query(sql)
        .bind(("name", name))
        .bind(("role", role))
        .bind(("email", email))
        .await
        .map_err(|e| e.to_string())?
        .take(0);

    match result {
        Ok(Some(node)) => Ok(node),
        Ok(None) => Err("Failed to create person node".into()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
async fn fetch_all_people(state: State<'_, AppState>) -> Result<Vec<PersonNode>, String> {
    let sql = "SELECT type::string(id) AS id, name, role, email FROM person;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;
    let people: Vec<PersonNode> = response.take(0).map_err(|e| e.to_string())?;
    Ok(people)
}

#[tauri::command]
async fn create_relationship(
    state: State<'_, AppState>,
    from_id: String,
    to_id: String,
    relation_type: String,
) -> Result<String, String> {
    // Uses SurrealDB native RELATE syntax to build directed graph edges
    let sql = format!(
        "RELATE r'{}'->{}->r'{}' SET relation_type = $rel;",
        from_id,
        relation_type.to_lowercase(),
        to_id
    );
    state
        .db
        .query(&sql)
        .bind(("rel", relation_type))
        .await
        .map_err(|e| e.to_string())?;
    Ok("Relationship created successfully".into())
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
        .invoke_handler(tauri::generate_handler![
            create_entity,
            fetch_all_entities,
            create_person,
            fetch_all_people,
            create_relationship
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
