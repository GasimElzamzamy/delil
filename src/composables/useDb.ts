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


export function useDb() {
    const entities = ref<EntityNode[]>([]);
    const people = ref<PersonNode[]>([]);
    const loading = ref(false);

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

    async function addEntity(name: string, entityType: string, location?: string) {
        await invoke<EntityNode>("create_entity", {
            name,
            entityType,
            location,
        });
        await loadEntities();
    }

    async function addPerson(name: string, role: string, email?: string) {
        await invoke<PersonNode>("create_person", {
            name,
            role,
            email,
        });
        await loadPeople();
    }

    async function linkNodes(fromId: string, toId: string, relationType: string) {
        await invoke<string>("create_relationship", {
            fromId,
            toId,
            relationType,
        });
    }

    async function loadRelationships() {
        try {
            return await invoke<RelationshipEdge[]>("fetch_all_relationships");
        } catch (err) {
            console.error("Error fetching relationships:", err);
            return [];
        }
    }

    return {
        entities,
        people,
        loading,
        loadEntities,
        loadPeople,
        loadRelationships,
        addEntity,
        addPerson,
        linkNodes,
    };
}