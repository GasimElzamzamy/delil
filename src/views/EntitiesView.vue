<script setup lang="ts">

import { ref, computed, watch, nextTick, onMounted } from 'vue';
import { useDb, type EntityNode } from '../composables/useDb';

const {
    entities,
    entityTypes,
    loadEntities,
    loadEntityTypes,
    addEntity,
    updateEntity,
    deleteEntity,
    getEntityDisplayName,
    formatFromTemplate,
} = useDb();

const entityViewMode = ref<'list' | 'form'>('list');
const editingEntityId = ref<string | null>(null);
const entityType = ref('');
const dynamicAttributes = ref<Record<string, any>>({});
const isPopulatingEdit = ref(false);


// Active schema matching the selected category
const activeTypeSchema = computed(() => {
    return entityTypes.value.find((t) => t.name === entityType.value);
});

// Clear attributes only when user manually switches category
watch(entityType, () => {
    if (isPopulatingEdit.value) return;
    dynamicAttributes.value = {};
});

function openCreateForm() {
    editingEntityId.value = null;
    entityType.value = '';
    dynamicAttributes.value = {};
    entityViewMode.value = 'form';
}

async function openEditForm(item: EntityNode) {
    isPopulatingEdit.value = true;
    editingEntityId.value = item.id || null;
    entityType.value = item.entity_type;
    dynamicAttributes.value = item.attributes ? { ...item.attributes } : {};
    entityViewMode.value = 'form';
    await nextTick();
    isPopulatingEdit.value = false;
}

async function handleSubmit() {
    if (!entityType.value) return;

    if (activeTypeSchema.value) {
        for (const field of activeTypeSchema.value.fields) {
            if (field.required && !dynamicAttributes.value[field.key]) {
                alert(`Required field missing: "${field.label}" is mandatory.`);
                return;
            }
        }
    }

    const derivedName = formatFromTemplate(
        activeTypeSchema.value,
        dynamicAttributes.value,
        activeTypeSchema.value?.label || entityType.value
    );

    try {
        if (editingEntityId.value) {
            await updateEntity(editingEntityId.value, derivedName, entityType.value, dynamicAttributes.value);
        } else {
            await addEntity(derivedName, entityType.value, undefined, dynamicAttributes.value);
        }
        editingEntityId.value = null;
        entityViewMode.value = 'list';
    } catch (err) {
        alert(`Failed to save Entity: ${err}`);
    }
}

async function handleDelete(id: string) {
    if (confirm(`Are you sure you want to delete entity ${id}?`)) {
        try {
            await deleteEntity(id);
        } catch (err) {
            alert(`Failed to delete entity: ${err}`);
        }
    }
}

onMounted(() => {
    loadEntities();
    loadEntityTypes();
});
</script>

<template>
    <section class="panel">
        <div class="panel-header-action">
            <div>
                <h3>Entities Directory</h3>
                <p>Manage node instances and their schema-defined attributes.</p>
            </div>
            <button v-if="entityViewMode === 'list'" class="btn-primary" @click="openCreateForm">+ Create
                Entity</button>
            <button v-else class="btn-secondary" @click="entityViewMode = 'list'">Back to List</button>
        </div>

        <!-- VIEW MODE 1: ENTITIES CARD DIRECTORY -->
        <div v-if="entityViewMode === 'list'" class="entities-grid">
            <div v-for="item in entities" :key="item.id" class="entity-card">
                <div class="card-main-info">
                    <code>{{ item.id }}</code>
                    <h4>{{ getEntityDisplayName(item) }}</h4>
                    <span class="badge">{{ item.entity_type }}</span>
                </div>

                <div v-if="item.attributes && Object.keys(item.attributes).length > 0" class="attr-box">
                    <div v-for="(v, k) in item.attributes" :key="k" class="attr-row">
                        <span class="attr-key">{{ k }}:</span>
                        <span class="attr-val">{{ v }}</span>
                    </div>
                </div>

                <div class="card-actions">
                    <button class="btn-secondary-sm" @click="openEditForm(item)">Edit</button>
                    <button class="btn-danger-sm" @click="handleDelete(item.id!)">Delete</button>
                </div>
            </div>
        </div>

        <!-- VIEW MODE 2: TYPE-FIRST SCHEMA FORM -->
        <form v-else @submit.prevent="handleSubmit" class="form">
            <h4>{{ editingEntityId ? 'Edit Entity Node' : 'Create Entity Node' }}</h4>

            <!-- Step 1: Select Entity Type FIRST -->
            <div class="field-group">
                <label>Entity Category / Type *</label>
                <select v-model="entityType" required :disabled="!!editingEntityId">
                    <option value="" disabled>-- Select Entity Type --</option>
                    <option v-for="t in entityTypes" :key="t.id" :value="t.name">
                        {{ t.label }} ({{ t.name }})
                    </option>
                </select>
            </div>

            <!-- Step 2: Render Schema Fields ONLY after type is selected -->
            <div v-if="entityType && activeTypeSchema" class="dynamic-schema-box">
                <h4>{{ activeTypeSchema.label }} Properties</h4>

                <div v-if="activeTypeSchema.fields.length === 0" class="no-fields-msg">
                    No custom schema fields configured for this type. You can add fields in Settings -> Entity Types
                    Management.
                </div>

                <div v-for="field in activeTypeSchema.fields" :key="field.key" class="dynamic-field">
                    <label>{{ field.label }} {{ field.required ? '*' : '(Optional)' }}</label>

                    <!-- Text Input -->
                    <input v-if="field.field_type === 'text'" v-model="dynamicAttributes[field.key]"
                        :placeholder="field.label" :required="field.required" />

                    <!-- Number Input -->
                    <input v-else-if="field.field_type === 'number'" type="number"
                        v-model.number="dynamicAttributes[field.key]" :placeholder="field.label"
                        :required="field.required" />

                    <!-- Dropdown Select -->
                    <select v-else-if="field.field_type === 'select'" v-model="dynamicAttributes[field.key]"
                        :required="field.required">
                        <option value="" disabled>Select {{ field.label }}</option>
                        <option
                            v-if="dynamicAttributes[field.key] && !(field.options || []).includes(dynamicAttributes[field.key])"
                            :value="dynamicAttributes[field.key]">
                            {{ dynamicAttributes[field.key] }} (legacy)
                        </option>
                        <option v-for="opt in field.options" :key="opt" :value="opt">{{ opt }}</option>
                    </select>
                </div>
            </div>

            <div v-if="entityType" class="form-actions">
                <button type="submit" class="btn-primary">Save Entity Node</button>
                <button type="button" class="btn-secondary" @click="entityViewMode = 'list'">Cancel</button>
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

.entities-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 1rem;
}

.entity-card {
    background: var(--bg-main);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 0.75rem;
}

.card-main-info {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
}

.card-main-info h4 {
    margin: 0;
    font-size: 1rem;
    color: var(--text-primary);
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
    width: fit-content;
}

.attr-box {
    background: var(--bg-panel);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 0.6rem;
    font-size: 0.8rem;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
}

.attr-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
}

.attr-key {
    color: var(--text-secondary);
    font-weight: 500;
}

.attr-val {
    color: var(--text-primary);
    font-weight: 600;
}

.card-actions {
    display: flex;
    gap: 0.5rem;
    border-top: 1px solid var(--border-color);
    padding-top: 0.65rem;
}

/* Form Styles */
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

.field-group label,
.dynamic-field label {
    font-size: 0.85rem;
    color: var(--text-secondary);
}

.field-group input,
.field-group select,
.dynamic-field input,
.dynamic-field select {
    width: 100%;
    background-color: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 0.65rem 0.85rem;
    font-size: 0.9rem;
    box-sizing: border-box;
}

.field-group input:focus,
.field-group select:focus,
.dynamic-field input:focus,
.dynamic-field select:focus {
    outline: none;
    border-color: var(--accent-color);
}

.dynamic-schema-box {
    background: var(--bg-main);
    border: 1px solid var(--border-color);
    border-radius: 6px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
}

.dynamic-schema-box h4 {
    margin: 0;
    font-size: 0.85rem;
    color: var(--accent-color);
    text-transform: uppercase;
    letter-spacing: 0.05em;
}

.dynamic-field {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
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
    transition: background 0.15s ease;
}

.btn-primary:hover {
    background: var(--accent-hover);
}

.btn-secondary {
    background: var(--bg-header);
    border: 1px solid var(--border-color);
    color: var(--text-primary);
    padding: 0.65rem 1rem;
    border-radius: 6px;
    cursor: pointer;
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
</style>