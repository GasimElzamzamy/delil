import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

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

const entities = ref<EntityNode[]>([]);
const people = ref<PersonNode[]>([]);
const relationships = ref<RelationshipEdge[]>([]);
const entityTypes = ref<EntityTypeSchema[]>([]);
const relationTypes = ref<RelationTypeSchema[]>([]);
const loading = ref(false);

export function useDb() {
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
        fields: FieldConfig[]
    ) {
        await invoke<EntityTypeSchema>("save_entity_type", {
            id,
            name,
            label,
            shape,
            color,
            icon,
            fields,
        });
        await loadEntityTypes();
    }

    async function deleteEntityType(id: string) {
        await invoke<string>("delete_entity_type", { id });
        await loadEntityTypes();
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
        deleteRelationType
    };
}