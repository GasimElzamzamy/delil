import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

export interface EntityNode {
    id?: string;
    name: string;
    entity_type: string;
    location?: string;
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

// Module-level global state shared across all components
const entities = ref<EntityNode[]>([]);
const people = ref<PersonNode[]>([]);
const relationships = ref<RelationshipEdge[]>([]);
const loading = ref(false);

export function useDb() {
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

    async function addEntity(name: string, entityType: string, location?: string) {
        await invoke<EntityNode>("create_entity", { name, entityType, location });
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

    async function deleteEntity(id: string) {
        await invoke<string>("delete_entity", { id });
        await loadEntities();
        await loadRelationships(); // Also refresh edges in case associated links changed
    }

    async function deletePerson(id: string) {
        await invoke<string>("delete_person", { id });
        await loadPeople();
        await loadRelationships();
    }

    async function updateEdge(edgeId: string, relationType: string) {
        await invoke<string>("update_relationship", { edgeId, relationType });
        await loadRelationships();
    }

    return {
        entities,
        people,
        relationships,
        loading,
        loadEntities,
        loadPeople,
        loadRelationships,
        addEntity,
        addPerson,
        linkNodes,
        deleteEdge,
        deleteEntity,
        deletePerson,
        updateEdge,
    };
}