import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

export interface EntityNode {
    id?: string;
    name: string;
    entity_type: string;
    location?: string;
}

export function useDb() {
    const entities = ref<EntityNode[]>([]);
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

    async function addEntity(name: string, entityType: string, location?: string) {
        try {
            await invoke<string>("create_entity", {
                name,
                entityType,
                location,
            });
            await loadEntities();
        } catch (err) {
            console.error("Error adding entity:", err);
        }
    }

    return {
        entities,
        loading,
        loadEntities,
        addEntity,
    };
}