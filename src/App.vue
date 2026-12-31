<script setup lang="ts">
import { ref, onMounted, computed, watch } from 'vue';
import { useDb } from './composables/useDb';
import Sidebar, { type TabType } from './components/Sidebar.vue';
import DashboardView from './views/DashboardView.vue';
import NetworkMapView from './views/NetworkMapView.vue';
import EntitiesView from './views/EntitiesView.vue';
import RelationshipsView from './views/RelationshipsView.vue';
import DataTransferView from './views/DataTransferView.vue';
import SettingsView from './views/SettingsView.vue';
import { useTheme } from './composables/useTheme';

const {
  entities,
  people,
  relationships,
  relationTypes,
  loadEntities,
  loadPeople,
  loadRelationships,
  loadEntityTypes,
  loadRelationTypes,
  linkNodes,
  deleteEdge,
} = useDb();

useTheme();

const activeTab = ref<TabType>('dashboard');

// Relationship Form state
const fromNodeId = ref('');
const toNodeId = ref('');
const relationType = ref('');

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

async function handleRelationshipSubmit() {
  if (!fromNodeId.value || !toNodeId.value) return;
  try {
    await linkNodes(fromNodeId.value, toNodeId.value, relationType.value);
    fromNodeId.value = '';
    toNodeId.value = '';
  } catch (err: any) {
    alert(err);
  }
}

async function handleDeleteEdge(id: string) {
  if (confirm(`Delete edge ${id}?`)) {
    await deleteEdge(id);
  }
}
// Clear selected endpoints if relationType changes so invalid selections aren't submitted
watch(relationType, () => {
  fromNodeId.value = '';
  toNodeId.value = '';
});

onMounted(() => {
  loadEntities();
  loadPeople();
  loadRelationships();
  loadEntityTypes();
  loadRelationTypes();
});
</script>

<template>
  <div class="app-layout">
    <Sidebar :active-tab="activeTab" @select-tab="(tab) => activeTab = tab" />

    <main class="workspace">
      <header class="workspace-header">
        <h2>{{ activeTab.toUpperCase() }} WORKSPACE</h2>
      </header>

      <div class="workspace-content">
        <DashboardView v-if="activeTab === 'dashboard'" :entity-count="entities.length" :people-count="people.length"
          @navigate="(tab) => activeTab = tab as TabType" />

        <NetworkMapView v-if="activeTab === 'map'" />
        <EntitiesView v-if="activeTab === 'entities'" />
        <RelationshipsView v-if="activeTab === 'relationships'" />
        <DataTransferView v-if="activeTab === 'data'" />
        <SettingsView v-if="activeTab === 'settings'" />
      </div>
    </main>
  </div>
</template>

<style scoped>
.app-layout {
  display: flex;
  height: 100vh;
  width: 100vw;
  background-color: var(--bg-main);
  color: var(--text-primary);
  overflow: hidden;
}

.workspace {
  flex: 1;
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
}

.workspace-header {
  padding: 1rem 1.75rem;
  border-bottom: 1px solid var(--border-color);
  background-color: var(--bg-header);
  flex-shrink: 0;
}

.workspace-header h2 {
  margin: 0;
  font-size: 0.85rem;
  letter-spacing: 0.05em;
  color: var(--text-secondary);
}

.workspace-content {
  padding: 1.5rem;
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}

.panel {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1.5rem;
  max-width: 900px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.panel-header h3 {
  margin: 0;
  font-size: 1.1rem;
  color: var(--text-primary);
}

.panel-header p {
  margin: 0.2rem 0 0;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.form-field {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.form-field label {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.form-field select {
  width: 100%;
  background-color: var(--bg-input);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  padding: 0.65rem 0.85rem;
  font-size: 0.9rem;
}

.form-field select:focus {
  outline: none;
  border-color: var(--accent-color);
}

.btn-primary {
  background: var(--accent-color);
  color: #ffffff;
  border: none;
  padding: 0.7rem;
  border-radius: 6px;
  font-weight: 600;
  font-size: 0.9rem;
  cursor: pointer;
}

.btn-primary:hover {
  background: var(--accent-hover);
}

.edges-list h4 {
  margin: 0 0 0.75rem 0;
  font-size: 0.95rem;
  color: var(--text-primary);
}

.list-container {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.edge-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  padding: 0.75rem 1rem;
  border-radius: 6px;
}

.edge-info {
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
}

.edge-flow {
  font-size: 0.85rem;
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
  padding: 0.15rem 0.4rem;
  border-radius: 4px;
  font-size: 0.75rem;
  font-weight: 600;
}

.btn-danger-sm {
  background: #e53e3e;
  color: white;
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