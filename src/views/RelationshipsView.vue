    <script setup lang="ts">

    import { ref, computed, watch, nextTick, onMounted } from 'vue';
    import { useDb, type RelationshipEdge } from '../composables/useDb';

    const viewMode = ref<'list' | 'form'>('list');
    const relationType = ref('');
    const fromNodeId = ref('');
    const toNodeId = ref('');
    const editingEdgeId = ref<string | null>(null);
    const isPopulatingEdit = ref(false);

    const {
        entities,
        relationships,
        relationTypes,
        loadEntities,
        loadRelationships,
        loadEntityTypes,
        loadRelationTypes,
        linkNodes,
        deleteEdge,
        updateEdge,
        getEntityDisplayName
    } = useDb();

    // Lookup map to display human-readable entity names instead of raw SurrealDB IDs
    const entityNameMap = computed(() => {
        const map = new Map<string, string>();
        for (const e of entities.value) {
            if (e.id) map.set(e.id, getEntityDisplayName(e));
        }
        return map;
    });

    const activeRelationSchema = computed(() =>
        relationTypes.value.find((r) => r.name === relationType.value)
    );

    const filteredFromEntities = computed(() => {
        const allowed = activeRelationSchema.value?.allowed_from || [];
        return allowed.length === 0
            ? entities.value
            : entities.value.filter((e) => allowed.includes(e.entity_type));
    });

    const filteredToEntities = computed(() => {
        const allowed = activeRelationSchema.value?.allowed_to || [];
        return allowed.length === 0
            ? entities.value
            : entities.value.filter((e) => allowed.includes(e.entity_type));
    });


    watch(relationType, () => {
        if (isPopulatingEdit.value) return;
        fromNodeId.value = '';
        toNodeId.value = '';
    });

    function openCreateForm() {
        editingEdgeId.value = null;
        relationType.value = '';
        fromNodeId.value = '';
        toNodeId.value = '';
        viewMode.value = 'form';
    }

    async function openEditForm(rel: RelationshipEdge) {
        isPopulatingEdit.value = true;
        editingEdgeId.value = rel.id || null;
        relationType.value = rel.relation_type || '';
        fromNodeId.value = rel.in;
        toNodeId.value = rel.out;
        viewMode.value = 'form';
        await nextTick();
        isPopulatingEdit.value = false;
    }

    async function handleSubmit() {
        if (!relationType.value || !fromNodeId.value || !toNodeId.value) return;
        try {
            if (editingEdgeId.value) {
                await updateEdge(editingEdgeId.value, fromNodeId.value, toNodeId.value, relationType.value);
            } else {
                await linkNodes(fromNodeId.value, toNodeId.value, relationType.value);
            }
            editingEdgeId.value = null;
            viewMode.value = 'list';
        } catch (err: any) {
            alert(err);
        }
    }

    async function handleDelete(id: string) {
        if (confirm(`Delete relationship edge ${id}?`)) {
            try {
                await deleteEdge(id);
            } catch (err) {
                alert(`Failed to delete edge: ${err}`);
            }
        }
    }

    onMounted(() => {
        loadEntities();
        loadEntityTypes();
        loadRelationTypes();
        loadRelationships();
    });
</script>

    <template>
        <section class="panel">
            <div class="panel-header-action">
                <div>
                    <h3>Graph Relationships</h3>
                    <p>Manage directed edges and enforce schema endpoint restrictions.</p>
                </div>
                <button v-if="viewMode === 'list'" class="btn-primary" @click="openCreateForm">+ Create Link</button>
                <button v-else class="btn-secondary" @click="viewMode = 'list'">Back to List</button>
            </div>

            <!-- VIEW MODE 1: EXISTING EDGES LIST -->
            <div v-if="viewMode === 'list'" class="list-container">
                <div v-if="relationships.length === 0" class="empty-msg">
                    No relationships created yet. Click "+ Create Link" to connect entities.
                </div>

                <div v-for="rel in relationships" :key="rel.id" class="edge-item">
                    <div class="edge-info">
                        <code>{{ rel.id }}</code>
                        <div class="edge-flow">
                            <strong>{{ entityNameMap.get(rel.in) || rel.in }}</strong>
                            <span class="arrow">➔</span>
                            <span class="badge">{{ rel.relation_type }}</span>
                            <span class="arrow">➔</span>
                            <strong>{{ entityNameMap.get(rel.out) || rel.out }}</strong>
                        </div>
                    </div>
                    <div class="edge-actions">
                        <button class="btn-secondary-sm" @click="openEditForm(rel)">Edit</button>
                        <button class="btn-danger-sm" @click="handleDelete(rel.id!)">Delete</button>
                    </div>
                </div>
            </div>

            <!-- VIEW MODE 2: TYPE-FIRST EDGE CREATION FORM -->
            <form v-else @submit.prevent="handleSubmit" class="form">
                <h4>{{ editingEdgeId ? 'Edit Graph Link' : 'Create Graph Link' }}</h4>

                <div class="field-group">
                    <label>Relationship Type *</label>
                    <select v-model="relationType" required>
                        <option value="" disabled>-- Select Relationship Type --</option>
                        <option v-for="rt in relationTypes" :key="rt.id" :value="rt.name">
                            {{ rt.label }} ({{ rt.name }})
                        </option>
                    </select>
                </div>

                <div v-if="relationType" class="field-group">
                    <label>Source Node (From) *</label>
                    <select v-model="fromNodeId" required>
                        <option value="" disabled>Select Source ({{ filteredFromEntities.length }} eligible)</option>
                        <option v-for="e in filteredFromEntities" :key="e.id" :value="e.id">
                            {{ getEntityDisplayName(e) }} [{{ e.entity_type }}]
                        </option>
                    </select>
                </div>

                <div v-if="relationType" class="field-group">
                    <label>Target Node (To) *</label>
                    <select v-model="toNodeId" required>
                        <option value="" disabled>Select Target ({{ filteredToEntities.length }} eligible)</option>
                        <option v-for="e in filteredToEntities" :key="e.id" :value="e.id">
                            {{ getEntityDisplayName(e) }} [{{ e.entity_type }}]
                        </option>
                    </select>
                </div>

                <div v-if="relationType" class="form-actions">
                    <button type="submit" class="btn-primary">Save Graph Link</button>
                    <button type="button" class="btn-secondary" @click="viewMode = 'list'">Cancel</button>
                </div>
            </form>
        </section>
    </template>

<style scoped>
.panel {
    background: var(--bg-panel);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 1.5rem;
    width: 100%;
    max-width: 900px;
    box-sizing: border-box;
    overflow-y: auto;
}

.panel-header-action {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1.25rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--border-color);
}

.panel-header-action h3 {
    margin: 0;
    font-size: 1.1rem;
    color: var(--text-primary);
}

.panel-header-action p {
    margin: 0.2rem 0 0;
    font-size: 0.85rem;
    color: var(--text-secondary);
}

.list-container {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
}

.empty-msg {
    font-size: 0.85rem;
    color: var(--text-secondary);
    font-style: italic;
}

.edge-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-main);
    border: 1px solid var(--border-color);
    padding: 0.85rem 1rem;
    border-radius: 6px;
}

.edge-info {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
}

.edge-flow {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.9rem;
    flex-wrap: wrap;
}

.arrow {
    color: var(--text-secondary);
}

code {
    background: var(--code-bg);
    color: var(--code-text);
    padding: 0.15rem 0.4rem;
    border-radius: 4px;
    font-family: monospace;
    font-size: 0.75rem;
    width: fit-content;
}

.badge {
    background: var(--code-bg);
    color: var(--accent-color);
    padding: 0.15rem 0.45rem;
    border-radius: 4px;
    font-size: 0.75rem;
    font-weight: 600;
}

.form {
    display: flex;
    flex-direction: column;
    gap: 1.1rem;
}

.form h4 {
    margin: 0;
    font-size: 1rem;
    color: var(--text-primary);
}

.field-group {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
}

.field-group label {
    font-size: 0.85rem;
    color: var(--text-secondary);
}

.field-group select {
    width: 100%;
    background-color: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 0.65rem 0.85rem;
    font-size: 0.9rem;
    box-sizing: border-box;
}

.field-group select:focus {
    outline: none;
    border-color: var(--accent-color);
}

.form-actions {
    display: flex;
    gap: 0.75rem;
    margin-top: 0.5rem;
}

.btn-primary {
    background: var(--accent-color);
    color: #fff;
    border: none;
    padding: 0.65rem 1.2rem;
    border-radius: 6px;
    cursor: pointer;
    font-weight: 600;
}

.btn-secondary {
    background: var(--bg-header);
    border: 1px solid var(--border-color);
    color: var(--text-primary);
    padding: 0.65rem 1rem;
    border-radius: 6px;
    cursor: pointer;
}

.btn-danger-sm {
    background: #e53e3e;
    color: #fff;
    border: none;
    padding: 0.35rem 0.75rem;
    border-radius: 4px;
    cursor: pointer;
    font-size: 0.8rem;
}

.btn-danger-sm:hover {
    background: #c53030;
}

.edge-actions {
    display: flex;
    gap: 0.5rem;
}

.btn-secondary-sm {
    background: var(--bg-header);
    border: 1px solid var(--border-color);
    color: var(--text-primary);
    padding: 0.35rem 0.75rem;
    border-radius: 4px;
    cursor: pointer;
    font-size: 0.8rem;
}

.btn-secondary-sm:hover {
    background: var(--border-color);
}
</style>