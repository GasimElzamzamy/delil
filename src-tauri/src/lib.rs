use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};
use tauri::Manager;
use tauri::State;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupSummary {
    pub path: String,
    pub bytes: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RestoreSummary {
    pub restored_from: String,
    pub safety_backup_path: String,
}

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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CsvPreviewResult {
    pub headers: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub total_rows: usize,
    pub delimiter: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportSummary {
    pub imported: usize,
    pub updated: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ReportExportPayload {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub include_edges_sheet: bool,
    pub edge_headers: Vec<String>,
    pub edge_rows: Vec<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExportSummary {
    pub path: String,
    pub row_count: usize,
    pub edge_count: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NodePosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct GraphLayoutRecord {
    pub positions: HashMap<String, NodePosition>,
}

#[tauri::command]
async fn fetch_graph_positions(
    state: State<'_, AppState>,
) -> Result<HashMap<String, NodePosition>, String> {
    let mut res = state
        .db
        .query("SELECT positions FROM graph_layout:default;")
        .await
        .map_err(|e| e.to_string())?;

    let record: Option<GraphLayoutRecord> = res.take(0).unwrap_or(None);
    Ok(record.map(|r| r.positions).unwrap_or_default())
}

#[tauri::command]
async fn save_graph_positions(
    state: State<'_, AppState>,
    positions: HashMap<String, NodePosition>,
) -> Result<(), String> {
    state
        .db
        .query("UPSERT graph_layout:default SET positions = $positions;")
        .bind(("positions", positions))
        .await
        .map_err(|e| format!("Failed to save graph positions: {}", e))?;
    Ok(())
}

#[tauri::command]
async fn clear_graph_positions(state: State<'_, AppState>) -> Result<(), String> {
    state
        .db
        .query("DELETE graph_layout:default;")
        .await
        .map_err(|e| format!("Failed to clear graph positions: {}", e))?;
    Ok(())
}

// --- CSV Handeling ---
fn resolve_entity_name_rust(
    schema: &EntityTypeSchema,
    attrs: &serde_json::Map<String, serde_json::Value>,
) -> String {
    if let Some(tmpl) = &schema.label_template {
        let trimmed = tmpl.trim();
        if !trimmed.is_empty() {
            let mut out = trimmed.to_string();
            for field in &schema.fields {
                let token = format!("{{{}}}", field.key);
                let val_str = attrs
                    .get(&field.key)
                    .and_then(|v| match v {
                        serde_json::Value::String(s) => Some(s.trim().to_string()),
                        serde_json::Value::Number(n) => Some(n.to_string()),
                        _ => None,
                    })
                    .unwrap_or_default();
                out = out.replace(&token, &val_str);
            }
            out = out.replace("()", "").replace("[]", "");
            let cleaned: Vec<&str> = out.split_whitespace().collect();
            let joined = cleaned.join(" ");
            let stripped = joined
                .trim_matches(|c: char| {
                    c == '-' || c == '|' || c == '/' || c == ':' || c.is_whitespace()
                })
                .to_string();
            if !stripped.is_empty() {
                return stripped;
            }
        }
    }

    for field in &schema.fields {
        if let Some(val) = attrs.get(&field.key) {
            let s = match val {
                serde_json::Value::String(s) => s.trim().to_string(),
                serde_json::Value::Number(n) => n.to_string(),
                _ => String::new(),
            };
            if !s.is_empty() {
                return s;
            }
        }
    }
    schema.label.clone()
}

fn resolve_csv_delimiter_from_text(content: &str, override_delim: Option<&str>) -> u8 {
    match override_delim {
        Some(",") => return b',',
        Some(";") => return b';',
        Some("\t") | Some("tab") => return b'\t',
        Some("|") => return b'|',
        _ => {}
    }

    if let Some(first_line) = content.lines().next() {
        let semi = first_line.matches(';').count();
        let comma = first_line.matches(',').count();
        let tab = first_line.matches('\t').count();
        let pipe = first_line.matches('|').count();
        if semi > comma && semi >= tab && semi >= pipe {
            return b';';
        }
        if tab > comma && tab > semi && tab >= pipe {
            return b'\t';
        }
        if pipe > comma && pipe > semi && pipe > tab {
            return b'|';
        }
    }
    b','
}

fn read_csv_text(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Failed to read CSV file: {}", e))?;

    // Strip UTF-8 BOM if present
    let content_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);

    // 1. Try strict UTF-8 first
    if let Ok(text) = std::str::from_utf8(content_bytes) {
        return Ok(text.to_string());
    }

    // 2. Fallback to Windows-1254 (Turkish legacy Excel/CSV encoding)
    let (decoded, _, _) = encoding_rs::WINDOWS_1254.decode(content_bytes);
    Ok(decoded.into_owned())
}

#[tauri::command]
async fn inspect_csv_file(
    path: String,
    delimiter_override: Option<String>,
) -> Result<CsvPreviewResult, String> {
    let content = read_csv_text(&path)?;
    let delimiter = resolve_csv_delimiter_from_text(&content, delimiter_override.as_deref());
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(content.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| format!("Failed to read headers: {}", e))?
        .iter()
        .map(|h| h.trim_start_matches('\u{feff}').trim().to_string())
        .collect();

    let mut sample_rows = Vec::new();
    let mut total_rows = 0usize;

    for result in rdr.records() {
        if let Ok(record) = result {
            total_rows += 1;
            if sample_rows.len() < 5 {
                sample_rows.push(record.iter().map(|c| c.trim().to_string()).collect());
            }
        }
    }

    let delim_label = if delimiter == b'\t' {
        "\\t".to_string()
    } else {
        (delimiter as char).to_string()
    };

    Ok(CsvPreviewResult {
        headers,
        sample_rows,
        total_rows,
        delimiter: delim_label,
    })
}

#[tauri::command]
async fn import_entities_csv(
    state: State<'_, AppState>,
    path: String,
    entity_type: String,
    column_mapping: HashMap<String, String>,
    dedup_field: String,
    dedup_mode: String,
    unknown_option_mode: String, // "auto_add" | "clear" | "skip"
    delimiter_override: Option<String>,
) -> Result<ImportSummary, String> {
    // 1. Load target EntityTypeSchema
    let mut schema_res = state
        .db
        .query("SELECT type::string(id) AS id, name, label, shape, color, icon, label_template, fields FROM entity_type WHERE name = $name;")
        .bind(("name", entity_type.clone()))
        .await
        .map_err(|e| e.to_string())?;
    let schemas: Vec<EntityTypeSchema> = schema_res.take(0).unwrap_or_default();
    let mut schema = schemas
        .into_iter()
        .next()
        .ok_or_else(|| format!("Entity type '{}' not found", entity_type))?;

    // 2. Load existing entities for deduplication
    let mut existing_res = state
        .db
        .query("SELECT type::string(id) AS id, name, entity_type, location, attributes FROM entity WHERE entity_type = $etype;")
        .bind(("etype", entity_type.clone()))
        .await
        .map_err(|e| e.to_string())?;
    let existing_entities: Vec<EntityNode> = existing_res.take(0).unwrap_or_default();

    let mut existing_index: HashMap<String, String> = HashMap::new();
    for ent in &existing_entities {
        let key_val = if dedup_field == "__name__" {
            Some(ent.name.clone())
        } else {
            ent.attributes
                .as_ref()
                .and_then(|a| a.get(&dedup_field))
                .and_then(|v| match v {
                    serde_json::Value::String(s) => Some(s.clone()),
                    serde_json::Value::Number(n) => Some(n.to_string()),
                    _ => None,
                })
        };
        if let (Some(kv), Some(id)) = (key_val, &ent.id) {
            let norm = kv.trim().to_lowercase();
            if !norm.is_empty() {
                existing_index.insert(norm, id.clone());
            }
        }
    }

    // 3. Parse CSV rows
    let content = read_csv_text(&path)?;
    let delimiter = resolve_csv_delimiter_from_text(&content, delimiter_override.as_deref());
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(content.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|h| h.trim_start_matches('\u{feff}').trim().to_string())
        .collect();
    let header_idx: HashMap<String, usize> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| (h.clone(), i))
        .collect();

    let mut summary = ImportSummary {
        imported: 0,
        updated: 0,
        skipped: 0,
        errors: Vec::new(),
    };
    let mut schema_options_added = false;

    for (row_num, result) in rdr.records().enumerate() {
        let line_no = row_num + 2;
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                summary
                    .errors
                    .push(format!("Row {}: CSV parse error ({})", line_no, e));
                summary.skipped += 1;
                continue;
            }
        };

        let mut attrs = serde_json::Map::new();
        let mut row_valid = true;

        for field in &mut schema.fields {
            let raw_val = column_mapping
                .get(&field.key)
                .and_then(|csv_col| header_idx.get(csv_col))
                .and_then(|&idx| record.get(idx))
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            if raw_val.is_empty() {
                if field.required {
                    summary.errors.push(format!(
                        "Row {}: Missing required field '{}'",
                        line_no, field.label
                    ));
                    row_valid = false;
                    break;
                }
                continue;
            }

            match field.field_type.as_str() {
                "number" => match raw_val.parse::<f64>() {
                    Ok(num) => {
                        attrs.insert(field.key.clone(), serde_json::json!(num));
                    }
                    Err(_) => {
                        summary.errors.push(format!(
                            "Row {}: Invalid number '{}' for '{}'",
                            line_no, raw_val, field.label
                        ));
                        row_valid = false;
                        break;
                    }
                },
                "select" => {
                    let opts = field.options.get_or_insert_with(Vec::new);
                    let existing_opt = opts
                        .iter()
                        .find(|o| o.eq_ignore_ascii_case(&raw_val))
                        .cloned();

                    if let Some(matched_opt) = existing_opt {
                        attrs.insert(field.key.clone(), serde_json::Value::String(matched_opt));
                    } else if unknown_option_mode == "auto_add" {
                        opts.push(raw_val.clone());
                        schema_options_added = true;
                        attrs.insert(field.key.clone(), serde_json::Value::String(raw_val));
                    } else if unknown_option_mode == "clear" {
                        if field.required {
                            summary.errors.push(format!(
                                "Row {}: Required select field '{}' had unknown option '{}'",
                                line_no, field.label, raw_val
                            ));
                            row_valid = false;
                            break;
                        }
                        // Leave attribute blank
                    } else {
                        summary.errors.push(format!(
                            "Row {}: Value '{}' not in allowed options for '{}'",
                            line_no, raw_val, field.label
                        ));
                        row_valid = false;
                        break;
                    }
                }
                _ => {
                    attrs.insert(field.key.clone(), serde_json::Value::String(raw_val));
                }
            }
        }

        if !row_valid {
            summary.skipped += 1;
            continue;
        }

        let resolved_name = resolve_entity_name_rust(&schema, &attrs);
        let attrs_val = serde_json::Value::Object(attrs.clone());

        let match_val = if dedup_field == "__name__" {
            Some(resolved_name.clone())
        } else {
            attrs.get(&dedup_field).and_then(|v| match v {
                serde_json::Value::String(s) => Some(s.clone()),
                serde_json::Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
        };

        let matched_id = match_val
            .as_ref()
            .map(|v| v.trim().to_lowercase())
            .and_then(|norm| existing_index.get(&norm).cloned());

        if let Some(target_id) = matched_id {
            if dedup_mode == "skip" {
                summary.skipped += 1;
                continue;
            } else if dedup_mode == "update" {
                let sql = format!(
                    "UPDATE {} SET name = $name, attributes = $attributes;",
                    target_id
                );
                if let Err(e) = state
                    .db
                    .query(&sql)
                    .bind(("name", resolved_name))
                    .bind(("attributes", attrs_val))
                    .await
                {
                    summary
                        .errors
                        .push(format!("Row {}: Update failed ({})", line_no, e));
                    summary.skipped += 1;
                } else {
                    summary.updated += 1;
                }
                continue;
            }
        }

        let create_sql = "CREATE ONLY entity SET name = $name, entity_type = $etype, attributes = $attributes RETURN type::string(id) AS id, name, entity_type, location, attributes;";
        match state
            .db
            .query(create_sql)
            .bind(("name", resolved_name))
            .bind(("etype", entity_type.clone()))
            .bind(("attributes", attrs_val))
            .await
        {
            Ok(mut res) => {
                if let Ok(Some(created)) = res.take::<Option<EntityNode>>(0) {
                    if let (Some(kv), Some(new_id)) = (match_val, created.id) {
                        existing_index.insert(kv.trim().to_lowercase(), new_id);
                    }
                }
                summary.imported += 1;
            }
            Err(e) => {
                summary
                    .errors
                    .push(format!("Row {}: Insert failed ({})", line_no, e));
                summary.skipped += 1;
            }
        }
    }

    // 4. Persist newly discovered dropdown options back to EntityTypeSchema
    if schema_options_added {
        if let Some(schema_id) = &schema.id {
            let update_schema_sql = format!("UPDATE {} SET fields = $fields;", schema_id);
            let _ = state
                .db
                .query(&update_schema_sql)
                .bind(("fields", schema.fields))
                .await;
        }
    }

    Ok(summary)
}

#[tauri::command]
async fn import_relationships_csv(
    state: State<'_, AppState>,
    path: String,
    delimiter_override: Option<String>,
    relation_type: String,
    from_column: String,
    to_column: String,
) -> Result<ImportSummary, String> {
    let edge_table = relation_type.to_lowercase().replace(' ', "_");

    // 1. Fetch RelationTypeSchema
    let schema_sql = format!(
        "SELECT type::string(id) AS id, name, label, allowed_from, allowed_to FROM relation_type:{};",
        edge_table
    );
    let mut schema_res = state
        .db
        .query(&schema_sql)
        .await
        .map_err(|e| e.to_string())?;
    let rel_schema: RelationTypeSchema = schema_res
        .take::<Option<RelationTypeSchema>>(0)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Relation type '{}' not found", relation_type))?;

    // 2. Build lookup map of all entities (by ID and by lowercase name)
    let mut ent_res = state
        .db
        .query(
            "SELECT type::string(id) AS id, name, entity_type, location, attributes FROM entity;",
        )
        .await
        .map_err(|e| e.to_string())?;
    let all_entities: Vec<EntityNode> = ent_res.take(0).unwrap_or_default();

    let mut node_lookup: HashMap<String, (String, String)> = HashMap::new(); // key -> (id, entity_type)
    for e in all_entities {
        if let Some(id) = e.id {
            node_lookup.insert(id.to_lowercase(), (id.clone(), e.entity_type.clone()));
            node_lookup.insert(e.name.trim().to_lowercase(), (id, e.entity_type));
        }
    }

    // 3. Parse CSV rows
    let content = read_csv_text(&path)?;
    let delimiter = resolve_csv_delimiter_from_text(&content, delimiter_override.as_deref());
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(content.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|h| h.trim_start_matches('\u{feff}').trim().to_string())
        .collect();
    let from_idx = headers
        .iter()
        .position(|h| h == &from_column)
        .ok_or_else(|| format!("Source column '{}' not found", from_column))?;
    let to_idx = headers
        .iter()
        .position(|h| h == &to_column)
        .ok_or_else(|| format!("Target column '{}' not found", to_column))?;

    let mut summary = ImportSummary {
        imported: 0,
        updated: 0,
        skipped: 0,
        errors: Vec::new(),
    };

    for (row_num, result) in rdr.records().enumerate() {
        let line_no = row_num + 2;
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                summary
                    .errors
                    .push(format!("Row {}: CSV parse error ({})", line_no, e));
                summary.skipped += 1;
                continue;
            }
        };

        let from_raw = record.get(from_idx).unwrap_or("").trim();
        let to_raw = record.get(to_idx).unwrap_or("").trim();

        if from_raw.is_empty() || to_raw.is_empty() {
            summary
                .errors
                .push(format!("Row {}: Empty source or target value", line_no));
            summary.skipped += 1;
            continue;
        }

        let (from_id, from_type) = match node_lookup.get(&from_raw.to_lowercase()) {
            Some(pair) => pair.clone(),
            None => {
                summary.errors.push(format!(
                    "Row {}: Source entity '{}' not found",
                    line_no, from_raw
                ));
                summary.skipped += 1;
                continue;
            }
        };

        let (to_id, to_type) = match node_lookup.get(&to_raw.to_lowercase()) {
            Some(pair) => pair.clone(),
            None => {
                summary.errors.push(format!(
                    "Row {}: Target entity '{}' not found",
                    line_no, to_raw
                ));
                summary.skipped += 1;
                continue;
            }
        };

        if !rel_schema.allowed_from.is_empty() && !rel_schema.allowed_from.contains(&from_type) {
            summary.errors.push(format!(
                "Row {}: '{}' cannot originate from type '{}'",
                line_no, rel_schema.label, from_type
            ));
            summary.skipped += 1;
            continue;
        }

        if !rel_schema.allowed_to.is_empty() && !rel_schema.allowed_to.contains(&to_type) {
            summary.errors.push(format!(
                "Row {}: '{}' cannot target type '{}'",
                line_no, rel_schema.label, to_type
            ));
            summary.skipped += 1;
            continue;
        }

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
            summary.skipped += 1;
            continue;
        }

        let relate_sql = format!(
            "RELATE {} -> {} -> {} SET relation_type = $rel;",
            from_id, edge_table, to_id
        );
        if let Err(e) = state
            .db
            .query(&relate_sql)
            .bind(("rel", relation_type.clone()))
            .await
        {
            summary
                .errors
                .push(format!("Row {}: Link failed ({})", line_no, e));
            summary.skipped += 1;
        } else {
            summary.imported += 1;
        }
    }

    Ok(summary)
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

#[tauri::command]
async fn export_backup(state: State<'_, AppState>, path: String) -> Result<BackupSummary, String> {
    state
        .db
        .export(&path)
        .await
        .map_err(|e| format!("Backup export failed: {}", e))?;

    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    Ok(BackupSummary { path, bytes })
}

#[tauri::command]
async fn import_backup(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    path: String,
) -> Result<RestoreSummary, String> {
    if !std::path::Path::new(&path).exists() {
        return Err("Selected backup file does not exist.".into());
    }

    // 1. Write a safety snapshot before restoring
    let backup_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {}", e))?
        .join("safety_backups");

    std::fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create safety backup folder: {}", e))?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let safety_path = backup_dir.join(format!("pre_restore_{}.surql", ts));
    state
        .db
        .export(&safety_path)
        .await
        .map_err(|e| format!("Safety snapshot failed (restore aborted): {}", e))?;

    // 2. Import the selected .surql snapshot
    state
        .db
        .import(&path)
        .await
        .map_err(|e| format!("Backup restore failed: {}", e))?;

    Ok(RestoreSummary {
        restored_from: path,
        safety_backup_path: safety_path.to_string_lossy().to_string(),
    })
}

#[tauri::command]
async fn export_report_csv(
    path: String,
    payload: ReportExportPayload,
) -> Result<ExportSummary, String> {
    use std::io::Write;

    let mut file = File::create(&path).map_err(|e| format!("Failed to create CSV file: {}", e))?;
    // Write UTF-8 BOM so Excel opens Turkish/Arabic characters correctly
    file.write_all(&[0xEF, 0xBB, 0xBF])
        .map_err(|e| format!("Failed to write UTF-8 BOM: {}", e))?;

    let mut wtr = csv::WriterBuilder::new().from_writer(file);
    wtr.write_record(&payload.headers)
        .map_err(|e| format!("Failed to write headers: {}", e))?;

    for row in &payload.rows {
        wtr.write_record(row)
            .map_err(|e| format!("Failed to write row: {}", e))?;
    }

    wtr.flush()
        .map_err(|e| format!("Failed to flush CSV: {}", e))?;

    Ok(ExportSummary {
        path,
        row_count: payload.rows.len(),
        edge_count: 0,
    })
}

#[tauri::command]
async fn export_report_xlsx(
    path: String,
    payload: ReportExportPayload,
) -> Result<ExportSummary, String> {
    use rust_xlsxwriter::{Format, Workbook};

    let mut workbook = Workbook::new();
    let header_format = Format::new().set_bold();

    // Sheet 1: Filtered Entities
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Filtered Entities")
        .map_err(|e| e.to_string())?;

    for (col, h) in payload.headers.iter().enumerate() {
        sheet
            .write_with_format(0, col as u16, h, &header_format)
            .map_err(|e| e.to_string())?;
    }

    for (r_idx, row) in payload.rows.iter().enumerate() {
        for (c_idx, val) in row.iter().enumerate() {
            // Write numeric strings as real Excel numbers when possible
            if let Ok(num) = val.parse::<f64>() {
                if !val.trim().is_empty() && !val.starts_with('0') {
                    sheet
                        .write_number((r_idx + 1) as u32, c_idx as u16, num)
                        .map_err(|e| e.to_string())?;
                    continue;
                }
            }
            sheet
                .write_string((r_idx + 1) as u32, c_idx as u16, val)
                .map_err(|e| e.to_string())?;
        }
    }
    sheet.autofit();

    // Optional Sheet 2: Relationships between filtered entities
    let mut written_edges = 0usize;
    if payload.include_edges_sheet && !payload.edge_headers.is_empty() {
        let edge_sheet = workbook.add_worksheet();
        edge_sheet
            .set_name("Relationships")
            .map_err(|e| e.to_string())?;

        for (col, h) in payload.edge_headers.iter().enumerate() {
            edge_sheet
                .write_with_format(0, col as u16, h, &header_format)
                .map_err(|e| e.to_string())?;
        }

        for (r_idx, row) in payload.edge_rows.iter().enumerate() {
            for (c_idx, val) in row.iter().enumerate() {
                edge_sheet
                    .write_string((r_idx + 1) as u32, c_idx as u16, val)
                    .map_err(|e| e.to_string())?;
            }
        }
        edge_sheet.autofit();
        written_edges = payload.edge_rows.len();
    }

    workbook
        .save(&path)
        .map_err(|e| format!("Failed to save Excel workbook: {}", e))?;

    Ok(ExportSummary {
        path,
        row_count: payload.rows.len(),
        edge_count: written_edges,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async move {
                let db_path = if cfg!(debug_assertions) {
                    // Dev (npm run tauri dev): keeps using your local folder with test records
                    std::path::PathBuf::from("../.delil.db")
                } else {
                    // Release (npm run tauri build): official per-user OS data dir (starts clean & empty)
                    let dir = handle
                        .path()
                        .app_local_data_dir()
                        .expect("Failed to resolve app local data directory")
                        .join("delil.db");

                    std::fs::create_dir_all(&dir).expect("Failed to create database directory");

                    dir
                };

                let db = Surreal::new::<SurrealKv>(db_path)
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
            inspect_csv_file,
            import_entities_csv,
            import_relationships_csv,
            export_backup,
            import_backup,
            export_report_csv,
            export_report_xlsx,
            fetch_graph_positions,
            save_graph_positions,
            clear_graph_positions
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
