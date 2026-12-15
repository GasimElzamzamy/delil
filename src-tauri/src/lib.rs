use serde::{Deserialize, Serialize};
use std::sync::Arc;
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};
use tauri::{Manager, State};

pub struct AppState {
    pub db: Arc<Surreal<Db>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FieldConfig {
    pub key: String,
    pub label: String,
    pub field_type: String, // "text" | "number" | "select"
    pub required: bool,
    pub options: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityTypeSchema {
    pub id: Option<String>,
    pub name: String,
    pub label: String,
    pub shape: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub label_template: Option<String>,
    pub fields: Vec<FieldConfig>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RelationTypeSchema {
    pub id: Option<String>,
    pub name: String,              // e.g., "SUPPLIES_TO" (table name: supplies_to)
    pub label: String,             // e.g., "Supplies To"
    pub allowed_from: Vec<String>, // EntityType names; empty = allow all
    pub allowed_to: Vec<String>,   // EntityType names; empty = allow all
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityNode {
    pub id: Option<String>,
    pub name: String,
    pub entity_type: String,
    pub location: Option<String>,
    pub attributes: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PersonNode {
    pub id: Option<String>,
    pub name: String,
    pub role: String,
    pub email: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RelationshipEdge {
    pub id: Option<String>,
    pub r#in: String,
    pub out: String,
    pub relation_type: Option<String>,
}

// --- ENTITY TYPE CRUD COMMANDS ---

#[tauri::command]
async fn save_entity_type(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    label: String,
    shape: Option<String>,
    color: Option<String>,
    icon: Option<String>,
    label_template: Option<String>,
    fields: Vec<FieldConfig>,
) -> Result<EntityTypeSchema, String> {
    let record_id =
        id.unwrap_or_else(|| format!("entity_type:{}", name.to_lowercase().replace(' ', "_")));

    let sql = format!(
        "UPSERT {} SET name = $name, label = $label, shape = $shape, color = $color, icon = $icon, label_template = $label_template, fields = $fields RETURN type::string(id) AS id, name, label, shape, color, icon, label_template, fields;",
        record_id
    );

    let mut response = state
        .db
        .query(&sql)
        .bind(("name", name))
        .bind(("label", label))
        .bind(("shape", shape.unwrap_or_else(|| "ellipse".into())))
        .bind(("color", color.unwrap_or_else(|| "#3182ce".into())))
        .bind(("icon", icon))
        .bind(("label_template", label_template))
        .bind(("fields", fields))
        .await
        .map_err(|e| e.to_string())?;

    let schema: Option<EntityTypeSchema> = response.take(0).map_err(|e| e.to_string())?;
    schema.ok_or_else(|| "Failed to save entity type schema".into())
}

#[tauri::command]
async fn fetch_entity_types(state: State<'_, AppState>) -> Result<Vec<EntityTypeSchema>, String> {
    let sql = "SELECT type::string(id) AS id, name, label, shape, color, icon, label_template, fields FROM entity_type;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;
    let types: Vec<EntityTypeSchema> = response.take(0).unwrap_or_default();
    Ok(types)
}

#[tauri::command]
async fn delete_entity_type(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let sql = format!("DELETE {};", id);
    state.db.query(&sql).await.map_err(|e| e.to_string())?;
    Ok("Entity type deleted successfully".into())
}

#[tauri::command]
async fn save_relation_type(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    label: String,
    allowed_from: Vec<String>,
    allowed_to: Vec<String>,
) -> Result<RelationTypeSchema, String> {
    let table_slug = name.trim().to_lowercase().replace(' ', "_");
    let record_id = id.unwrap_or_else(|| format!("relation_type:{}", table_slug));

    let sql = format!(
        "UPSERT {} SET name = $name, label = $label, allowed_from = $allowed_from, allowed_to = $allowed_to RETURN type::string(id) AS id, name, label, allowed_from, allowed_to;",
        record_id
    );

    let mut response = state
        .db
        .query(&sql)
        .bind(("name", name.trim().to_uppercase().replace(' ', "_")))
        .bind(("label", label.trim().to_string()))
        .bind(("allowed_from", allowed_from))
        .bind(("allowed_to", allowed_to))
        .await
        .map_err(|e| e.to_string())?;

    // Ensure unique edge constraint on this relation's edge table
    let idx_sql = format!(
        "DEFINE INDEX IF NOT EXISTS unique_link ON TABLE {} FIELDS in, out UNIQUE;",
        table_slug
    );
    let _ = state.db.query(&idx_sql).await;

    let schema: Option<RelationTypeSchema> = response.take(0).map_err(|e| e.to_string())?;
    schema.ok_or_else(|| "Failed to save relation type schema".into())
}

#[tauri::command]
async fn fetch_relation_types(
    state: State<'_, AppState>,
) -> Result<Vec<RelationTypeSchema>, String> {
    let sql =
        "SELECT type::string(id) AS id, name, label, allowed_from, allowed_to FROM relation_type;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;
    Ok(response.take(0).unwrap_or_default())
}

#[tauri::command]
async fn delete_relation_type(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let sql = format!("DELETE {};", id);
    state.db.query(&sql).await.map_err(|e| e.to_string())?;
    Ok("Relation type deleted successfully".into())
}

// --- ENTITY CRUD COMMANDS ---

#[tauri::command]
async fn create_entity(
    state: State<'_, AppState>,
    name: String,
    entity_type: String,
    location: Option<String>,
    attributes: Option<serde_json::Value>,
) -> Result<EntityNode, String> {
    let sql = "CREATE ONLY entity SET name = $name, entity_type = $entity_type, location = $location, attributes = $attributes RETURN type::string(id) AS id, name, entity_type, location, attributes;";
    let result: Result<Option<EntityNode>, _> = state
        .db
        .query(sql)
        .bind(("name", name))
        .bind(("entity_type", entity_type))
        .bind(("location", location))
        .bind(("attributes", attributes.unwrap_or(serde_json::json!({}))))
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
async fn update_entity(
    state: State<'_, AppState>,
    id: String,
    name: String,
    entity_type: String,
    attributes: Option<serde_json::Value>,
) -> Result<EntityNode, String> {
    let sql = format!(
        "UPDATE {} SET name = $name, entity_type = $entity_type, attributes = $attributes RETURN type::string(id) AS id, name, entity_type, attributes;",
        id
    );
    let mut response = state
        .db
        .query(&sql)
        .bind(("name", name))
        .bind(("entity_type", entity_type))
        .bind(("attributes", attributes.unwrap_or(serde_json::json!({}))))
        .await
        .map_err(|e| e.to_string())?;

    let node: Option<EntityNode> = response.take(0).map_err(|e| e.to_string())?;
    node.ok_or_else(|| "Failed to update entity".into())
}

#[tauri::command]
async fn fetch_all_entities(state: State<'_, AppState>) -> Result<Vec<EntityNode>, String> {
    let sql = "SELECT type::string(id) AS id, name, entity_type, location, attributes FROM entity;";
    let mut response = state.db.query(sql).await.map_err(|e| e.to_string())?;
    let entities: Vec<EntityNode> = response.take(0).map_err(|e| e.to_string())?;
    Ok(entities)
}

#[tauri::command]
async fn delete_entity(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let sql = format!("DELETE {};", id);
    state.db.query(&sql).await.map_err(|e| e.to_string())?;
    Ok("Entity deleted successfully".into())
}

// --- PERSON CRUD COMMANDS ---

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
async fn delete_person(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let sql = format!("DELETE {};", id);
    state.db.query(&sql).await.map_err(|e| e.to_string())?;
    Ok("Person deleted successfully".into())
}

// --- RELATIONSHIP COMMANDS ---

#[tauri::command]
async fn create_relationship(
    state: State<'_, AppState>,
    from_id: String,
    to_id: String,
    relation_type: String,
) -> Result<String, String> {
    let edge_table = relation_type.to_lowercase().replace(' ', "_");

    // 1. Validate endpoint restrictions against RelationTypeSchema
    let schema_sql = format!("SELECT * FROM relation_type:{};", edge_table);
    let mut schema_res = state
        .db
        .query(&schema_sql)
        .await
        .map_err(|e| e.to_string())?;
    if let Ok(Some(schema)) = schema_res.take::<Option<RelationTypeSchema>>(0) {
        let mut nodes_res = state
            .db
            .query("SELECT type::string(id) AS id, name, entity_type, location, attributes FROM type::thing($from); SELECT type::string(id) AS id, name, entity_type, location, attributes FROM type::thing($to);")
            .bind(("from", from_id.clone()))
            .bind(("to", to_id.clone()))
            .await
            .map_err(|e| e.to_string())?;

        let from_node: Option<EntityNode> = nodes_res.take(0).unwrap_or(None);
        let to_node: Option<EntityNode> = nodes_res.take(1).unwrap_or(None);

        if !schema.allowed_from.is_empty() {
            let from_type = from_node.map(|n| n.entity_type).unwrap_or_default();
            if !schema.allowed_from.contains(&from_type) {
                return Err(format!(
                    "Restriction Error: '{}' cannot originate from type '{}'.",
                    schema.label, from_type
                ));
            }
        }
        if !schema.allowed_to.is_empty() {
            let to_type = to_node.map(|n| n.entity_type).unwrap_or_default();
            if !schema.allowed_to.contains(&to_type) {
                return Err(format!(
                    "Restriction Error: '{}' cannot target type '{}'.",
                    schema.label, to_type
                ));
            }
        }
    }

    // 2. Duplicate check
    let check_sql = format!(
        "SELECT type::string(id) AS id FROM {} WHERE in = type::thing($from) AND out = type::thing($to);",
        edge_table
    );
    let mut check_res = state
        .db
        .query(&check_sql)
        .bind(("from", from_id.clone()))
        .bind(("to", to_id.clone()))
        .await
        .map_err(|e| e.to_string())?;

    let existing: Vec<RelationshipEdge> = check_res.take(0).unwrap_or_default();
    if !existing.is_empty() {
        return Err(format!(
            "Duplicate Blocked: A '{}' relationship from '{}' to '{}' already exists.",
            relation_type, from_id, to_id
        ));
    }

    // 3. Create edge
    let sql = format!(
        "RELATE {} -> {} -> {} SET relation_type = $rel;",
        from_id, edge_table, to_id
    );
    state
        .db
        .query(&sql)
        .bind(("rel", relation_type))
        .await
        .map_err(|e| e.to_string())?;

    Ok("Relationship created successfully".into())
}

#[tauri::command]
async fn fetch_all_relationships(
    state: State<'_, AppState>,
) -> Result<Vec<RelationshipEdge>, String> {
    let mut type_res = state
        .db
        .query("SELECT type::string(id) AS id, name, label, allowed_from, allowed_to FROM relation_type;")
        .await
        .map_err(|e| e.to_string())?;
    let rel_types: Vec<RelationTypeSchema> = type_res.take(0).unwrap_or_default();

    let mut tables: Vec<String> = rel_types
        .into_iter()
        .map(|rt| rt.name.to_lowercase().replace(' ', "_"))
        .collect();

    if tables.is_empty() {
        return Ok(vec![]);
    }
    tables.sort();
    tables.dedup();

    let sql: String = tables
        .iter()
        .map(|t| format!("SELECT type::string(id) AS id, type::string(in) AS in, type::string(out) AS out, relation_type FROM {};", t))
        .collect::<Vec<_>>()
        .join("\n");

    let mut response = state.db.query(&sql).await.map_err(|e| e.to_string())?;
    let mut all_edges = Vec::new();
    for i in 0..tables.len() {
        if let Ok(edges) = response.take::<Vec<RelationshipEdge>>(i) {
            all_edges.extend(edges);
        }
    }
    Ok(all_edges)
}

#[tauri::command]
async fn delete_relationship(
    state: State<'_, AppState>,
    edge_id: String,
) -> Result<String, String> {
    let sql = format!("DELETE {};", edge_id);
    state.db.query(&sql).await.map_err(|e| e.to_string())?;
    Ok("Relationship deleted successfully".into())
}

#[tauri::command]
async fn update_relationship(
    state: State<'_, AppState>,
    old_edge_id: String,
    from_id: String,
    to_id: String,
    relation_type: String,
) -> Result<String, String> {
    let edge_table = relation_type.to_lowercase().replace(' ', "_");

    // 1. Validate endpoint restrictions against RelationTypeSchema
    let schema_sql = format!("SELECT * FROM relation_type:{};", edge_table);
    let mut schema_res = state
        .db
        .query(&schema_sql)
        .await
        .map_err(|e| e.to_string())?;
    if let Ok(Some(schema)) = schema_res.take::<Option<RelationTypeSchema>>(0) {
        let mut nodes_res = state
            .db
            .query("SELECT type::string(id) AS id, name, entity_type, location, attributes FROM type::thing($from); SELECT type::string(id) AS id, name, entity_type, location, attributes FROM type::thing($to);")
            .bind(("from", from_id.clone()))
            .bind(("to", to_id.clone()))
            .await
            .map_err(|e| e.to_string())?;

        let from_node: Option<EntityNode> = nodes_res.take(0).unwrap_or(None);
        let to_node: Option<EntityNode> = nodes_res.take(1).unwrap_or(None);

        if !schema.allowed_from.is_empty() {
            let from_type = from_node.map(|n| n.entity_type).unwrap_or_default();
            if !schema.allowed_from.contains(&from_type) {
                return Err(format!(
                    "Restriction Error: '{}' cannot originate from type '{}'.",
                    schema.label, from_type
                ));
            }
        }
        if !schema.allowed_to.is_empty() {
            let to_type = to_node.map(|n| n.entity_type).unwrap_or_default();
            if !schema.allowed_to.contains(&to_type) {
                return Err(format!(
                    "Restriction Error: '{}' cannot target type '{}'.",
                    schema.label, to_type
                ));
            }
        }
    }

    // 2. Duplicate check (ignore the edge currently being edited)
    let check_sql = format!(
        "SELECT type::string(id) AS id FROM {} WHERE in = type::thing($from) AND out = type::thing($to) AND id != type::thing($old_id);",
        edge_table
    );
    let mut check_res = state
        .db
        .query(&check_sql)
        .bind(("from", from_id.clone()))
        .bind(("to", to_id.clone()))
        .bind(("old_id", old_edge_id.clone()))
        .await
        .map_err(|e| e.to_string())?;

    let existing: Vec<RelationshipEdge> = check_res.take(0).unwrap_or_default();
    if !existing.is_empty() {
        return Err(format!(
            "Duplicate Blocked: Another '{}' relationship from '{}' to '{}' already exists.",
            relation_type, from_id, to_id
        ));
    }

    // 3. Delete old edge and create updated edge
    let delete_sql = format!("DELETE {};", old_edge_id);
    state
        .db
        .query(&delete_sql)
        .await
        .map_err(|e| e.to_string())?;

    let relate_sql = format!(
        "RELATE {} -> {} -> {} SET relation_type = $rel;",
        from_id, edge_table, to_id
    );
    state
        .db
        .query(&relate_sql)
        .bind(("rel", relation_type))
        .await
        .map_err(|e| e.to_string())?;

    Ok("Relationship updated successfully".into())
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

                let tables = [
                    "works_at",
                    "supplies_to",
                    "regulates",
                    "partners_with",
                    "funded_by",
                    "introduced_by",
                ];
                for t in tables {
                    let idx_sql = format!(
                        "DEFINE INDEX IF NOT EXISTS unique_link ON TABLE {} FIELDS in, out UNIQUE;",
                        t
                    );
                    let _ = db.query(&idx_sql).await;
                }

                handle.manage(AppState { db: Arc::new(db) });
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_entity,
            fetch_all_entities,
            delete_entity,
            create_person,
            fetch_all_people,
            delete_person,
            create_relationship,
            fetch_all_relationships,
            delete_relationship,
            update_relationship,
            save_entity_type,
            fetch_entity_types,
            delete_entity_type,
            update_entity,
            save_relation_type,
            fetch_relation_types,
            delete_relation_type,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
