import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

export interface NodePosition {
    x: number;
    y: number;
}

export interface CsvPreviewResult {
    headers: string[];
    sample_rows: string[][];
    total_rows: number;
    delimiter: string;
}

export interface ImportSummary {
    imported: number;
    updated: number;
    skipped: number;
    errors: string[];
}

export interface FieldConfig {
    key: string;
    label: string;
    field_type: "text" | "number" | "select";
    required: boolean;
    options?: string[];
}

export interface EntityTypeSchema {
    id?: string;
    name: string;
    label: string;
    shape?: string;
    color?: string;
    icon?: string;
    label_template?: string;
    fields: FieldConfig[];
}

export interface RelationTypeSchema {
    id?: string;
    name: string;
    label: string;
    allowed_from: string[];
    allowed_to: string[];
}


export interface EntityNode {
    id?: string;
    name: string;
    entity_type: string;
    location?: string;
    attributes?: Record<string, any>;
}

export interface PersonNode {
    id?: string;
    name: string;
    role: string;
    email?: string;
}

export interface RelationshipEdge {
    id?: string;
    in: string;
    out: string;
    relation_type?: string;
}

export interface BackupSummary {
    path: string;
    bytes: number;
}

export interface RestoreSummary {
    restored_from: string;
    safety_backup_path: string;
}

export interface ReportExportPayload {
    headers: string[];
    rows: string[][];
    include_edges_sheet: boolean;
    edge_headers: string[];
    edge_rows: string[][];
}

export interface ExportSummary {
    path: string;
    row_count: number;
    edge_count: number;
}

const entities = ref<EntityNode[]>([]);
const people = ref<PersonNode[]>([]);
const relationships = ref<RelationshipEdge[]>([]);
const entityTypes = ref<EntityTypeSchema[]>([]);
const relationTypes = ref<RelationTypeSchema[]>([]);
const loading = ref(false);

export function useDb() {
    async function inspectCsvFile(
        path: string,
        delimiterOverride?: string
    ): Promise<CsvPreviewResult> {
        return await invoke<CsvPreviewResult>("inspect_csv_file", {
            path,
            delimiterOverride: delimiterOverride && delimiterOverride !== "auto" ? delimiterOverride : null,
        });
    }

    async function importEntitiesCsv(
        path: string,
        entityType: string,
        columnMapping: Record<string, string>,
        dedupField: string,
        dedupMode: "skip" | "update" | "allow",
        unknownOptionMode: "auto_add" | "clear" | "skip",
        delimiterOverride?: string
    ): Promise<ImportSummary> {
        const res = await invoke<ImportSummary>("import_entities_csv", {
            path,
            entityType,
            columnMapping,
            dedupField,
            dedupMode,
            unknownOptionMode,
            delimiterOverride: delimiterOverride && delimiterOverride !== "auto" ? delimiterOverride : null,
        });
        await Promise.all([loadEntities(), loadEntityTypes()]);
        return res;
    }

    async function importRelationshipsCsv(
        path: string,
        relationType: string,
        fromColumn: string,
        toColumn: string,
        delimiterOverride?: string
    ): Promise<ImportSummary> {
        const res = await invoke<ImportSummary>("import_relationships_csv", {
            path,
            relationType,
            fromColumn,
            toColumn,
            delimiterOverride: delimiterOverride && delimiterOverride !== "auto" ? delimiterOverride : null,
        });
        await loadRelationships();
        return res;
    }

    async function loadEntityTypes() {
        try {
            entityTypes.value = await invoke<EntityTypeSchema[]>("fetch_entity_types");
        } catch (err) {
            console.error("Error fetching entity types:", err);
        }
    }

    async function saveEntityType(
        id: string | null,
        name: string,
        label: string,
        shape: string,
        color: string,
        icon: string,
        labelTemplate: string,
        fields: FieldConfig[]
    ) {
        await invoke<EntityTypeSchema>("save_entity_type", {
            id,
            name,
            label,
            shape,
            color,
            icon,
            labelTemplate: labelTemplate.trim() || null,
            fields,
        });
        await loadEntityTypes();
    }

    async function deleteEntityType(id: string) {
        await invoke<string>("delete_entity_type", { id });
        await loadEntityTypes();
    }

    function formatFromTemplate(
        schema: EntityTypeSchema | undefined,
        attributes: Record<string, any> | undefined,
        fallback: string,
        overrideTemplate?: string
    ): string {
        const attrs = attributes || {};
        const rawTemplate = overrideTemplate !== undefined ? overrideTemplate : schema?.label_template;
        const template = typeof rawTemplate === "string" ? rawTemplate.trim() : "";

        // If no template is defined, pick the first populated field in SCHEMA order
        if (!template) {
            if (schema?.fields?.length) {
                for (const field of schema.fields) {
                    const val = attrs[field.key];
                    if (val !== null && val !== undefined && String(val).trim() !== "") {
                        return String(val).trim();
                    }
                }
            }
            return fallback;
        }

        const normalize = (s: string) => s.trim().toLowerCase().replace(/[\s-]+/g, "_");

        // Build case-insensitive & label-aware lookup map for attributes
        const lookup = new Map<string, any>();
        for (const [k, v] of Object.entries(attrs)) {
            lookup.set(k, v);
            lookup.set(normalize(k), v);
        }
        if (schema?.fields?.length) {
            for (const f of schema.fields) {
                if (attrs[f.key] !== undefined) {
                    lookup.set(normalize(f.label), attrs[f.key]);
                }
            }
        }

        // 1. Replace any {token} placeholder (supports spaces, hyphens, and Unicode)
        let resolved = template.replace(/\{([^}]+)\}/g, (_, rawKey) => {
            const val = lookup.get(rawKey.trim()) ?? lookup.get(normalize(rawKey));
            return val !== null && val !== undefined ? String(val).trim() : "";
        });

        // 2. Strip empty parentheses/brackets left by blank optional fields
        resolved = resolved.replace(/\(\s*\)/g, "").replace(/\[\s*\]/g, "");

        // 3. Clean dangling or doubled delimiters
        resolved = resolved
            .replace(/\s*([-|/:])\s*(?=[-|/:]|$)/g, "")
            .replace(/^\s*[-|/:]\s*/g, "")
            .replace(/\s{2,}/g, " ")
            .trim();

        return resolved || fallback;
    }

    function getEntityDisplayName(entity: EntityNode): string {
        const schema = entityTypes.value.find((t) => t.name === entity.entity_type);
        return formatFromTemplate(
            schema,
            entity.attributes,
            entity.name || schema?.label || entity.entity_type
        );
    }

    async function loadRelationTypes() {
        try {
            relationTypes.value = await invoke<RelationTypeSchema[]>("fetch_relation_types");
        } catch (err) {
            console.error("Error fetching relation types:", err);
        }
    }

    async function saveRelationType(
        id: string | null,
        name: string,
        label: string,
        allowedFrom: string[],
        allowedTo: string[]
    ) {
        await invoke<RelationTypeSchema>("save_relation_type", {
            id,
            name,
            label,
            allowedFrom,
            allowedTo,
        });
        await loadRelationTypes();
    }

    async function deleteRelationType(id: string) {
        await invoke<string>("delete_relation_type", { id });
        await loadRelationTypes();
    }

    async function loadEntities() {
        loading.value = true;
        try {
            entities.value = await invoke<EntityNode[]>("fetch_all_entities");
        } catch (err) {
            console.error("Error fetching entities:", err);
        } finally {
            loading.value = false;
        }
    }

    async function loadPeople() {
        try {
            people.value = await invoke<PersonNode[]>("fetch_all_people");
        } catch (err) {
            console.error("Error fetching people:", err);
        }
    }

    async function loadRelationships() {
        try {
            relationships.value = await invoke<RelationshipEdge[]>("fetch_all_relationships");
            return relationships.value;
        } catch (err) {
            console.error("Error fetching relationships:", err);
            return [];
        }
    }

    async function addEntity(name: string, entityType: string, location?: string, attributes?: Record<string, any>) {
        await invoke<EntityNode>("create_entity", { name, entityType, location, attributes });
        await loadEntities();
    }

    async function updateEntity(id: string, name: string, entityType: string, attributes?: Record<string, any>) {
        await invoke<EntityNode>("update_entity", { id, name, entityType, attributes });
        await loadEntities();
    }

    async function addPerson(name: string, role: string, email?: string) {
        await invoke<PersonNode>("create_person", { name, role, email });
        await loadPeople();
    }

    async function linkNodes(fromId: string, toId: string, relationType: string) {
        await invoke<string>("create_relationship", { fromId, toId, relationType });
        await loadRelationships();
    }

    async function deleteEdge(edgeId: string) {
        await invoke<string>("delete_relationship", { edgeId });
        await loadRelationships();
    }

    async function updateEdge(oldEdgeId: string, fromId: string, toId: string, relationType: string) {
        await invoke<string>("update_relationship", { oldEdgeId, fromId, toId, relationType });
        await loadRelationships();
    }

    async function deleteEntity(id: string) {
        await invoke<string>("delete_entity", { id });
        await loadEntities();
        await loadRelationships();
    }

    async function deletePerson(id: string) {
        await invoke<string>("delete_person", { id });
        await loadPeople();
        await loadRelationships();
    }

    async function exportBackup(path: string): Promise<BackupSummary> {
        return await invoke<BackupSummary>("export_backup", { path });
    }

    async function importBackup(path: string): Promise<RestoreSummary> {
        const res = await invoke<RestoreSummary>("import_backup", { path });
        await Promise.all([
            loadEntityTypes(),
            loadRelationTypes(),
            loadEntities(),
            loadPeople(),
            loadRelationships(),
        ]);
        return res;
    }

    async function exportReportCsv(path: string, payload: ReportExportPayload): Promise<ExportSummary> {
        return await invoke<ExportSummary>("export_report_csv", { path, payload });
    }

    async function exportReportXlsx(path: string, payload: ReportExportPayload): Promise<ExportSummary> {
        return await invoke<ExportSummary>("export_report_xlsx", { path, payload });
    }

    async function loadGraphPositions(): Promise<Record<string, NodePosition>> {
        try {
            return await invoke<Record<string, NodePosition>>("fetch_graph_positions");
        } catch (err) {
            console.error("Error loading graph positions:", err);
            return {};
        }
    }

    async function saveGraphPositions(positions: Record<string, NodePosition>) {
        await invoke("save_graph_positions", { positions });
    }

    async function clearGraphPositions() {
        await invoke("clear_graph_positions");
    }

    return {
        entities,
        people,
        relationships,
        entityTypes,
        loading,
        loadEntityTypes,
        saveEntityType,
        deleteEntityType,
        updateEntity,
        loadEntities,
        loadPeople,
        loadRelationships,
        addEntity,
        addPerson,
        linkNodes,
        deleteEdge,
        updateEdge,
        deleteEntity,
        deletePerson,
        relationTypes,
        loadRelationTypes,
        saveRelationType,
        deleteRelationType,
        formatFromTemplate,
        getEntityDisplayName,
        inspectCsvFile,
        importEntitiesCsv,
        importRelationshipsCsv,
        exportBackup,
        importBackup,
        exportReportCsv,
        exportReportXlsx,
        loadGraphPositions,
        saveGraphPositions,
        clearGraphPositions
    };
}