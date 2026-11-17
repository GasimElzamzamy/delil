<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useDb } from './composables/useDb';
import Sidebar, { type TabType } from './components/Sidebar.vue';
import DashboardView from './views/DashboardView.vue';
import NetworkMapView from './views/NetworkMapView.vue';
import EntitiesView from './views/EntitiesView.vue';
import SettingsView from './views/SettingsView.vue';

const {
  entities,
  people,
  relationships,
  loadEntities,
  loadPeople,
  loadRelationships,
  loadEntityTypes,
  linkNodes,
  deleteEdge,
} = useDb();

const activeTab = ref<TabType>('dashboard');

// Relationship Form state
const fromNodeId = ref('');
const toNodeId = ref('');
const relationType = ref('WORKS_AT');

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

onMounted(() => {
  loadEntities();
  loadPeople();
  loadRelationships();
  loadEntityTypes();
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
        <SettingsView v-if="activeTab === 'settings'" />

        <!-- RELATIONSHIPS PANEL -->
        <section v-if="activeTab === 'relationships'" class="panel">
          <div class="panel-header">
            <h3>Connect Nodes (Graph Edge)</h3>
            <p>Create directed links between database entities.</p>
          </div>

          <form @submit.prevent="handleRelationshipSubmit" class="form">
            <div class="form-field">
              <label>Source Node (From):</label>
              <select v-model="fromNodeId" required>
                <option value="" disabled>Select Source</option>
                <optgroup label="Entities">
                  <option v-for="e in entities" :key="e.id" :value="e.id">{{ e.name }} ({{ e.id }})</option>
                </optgroup>
                <optgroup label="People">
                  <option v-for="p in people" :key="p.id" :value="p.id">{{ p.name }} ({{ p.id }})</option>
                </optgroup>
              </select>
            </div>

            <div class="form-field">
              <label>Relationship Type:</label>
              <select v-model="relationType">
                <option value="WORKS_AT">WORKS_AT (Person -> Entity)</option>
                <option value="SUPPLIES_TO">SUPPLIES_TO (Entity -> Entity)</option>
                <option value="REGULATES">REGULATES (Gov -> Entity)</option>
                <option value="PARTNERS_WITH">PARTNERS_WITH (Entity -> Entity)</option>
                <option value="FUNDED_BY">FUNDED_BY (Entity -> Entity)</option>
                <option value="INTRODUCED_BY">INTRODUCED_BY (Person -> Person)</option>
              </select>
            </div>

            <div class="form-field">
              <label>Target Node (To):</label>
              <select v-model="toNodeId" required>
                <option value="" disabled>Select Target</option>
                <optgroup label="Entities">
                  <option v-for="e in entities" :key="e.id" :value="e.id">{{ e.name }} ({{ e.id }})</option>
                </optgroup>
                <optgroup label="People">
                  <option v-for="p in people" :key="p.id" :value="p.id">{{ p.name }} ({{ p.id }})</option>
                </optgroup>
              </select>
            </div>

            <button type="submit" class="btn-primary">Create Graph Link</button>
          </form>

          <div class="edges-list">
            <h4>Existing Graph Edges ({{ relationships.length }})</h4>
            <div class="list-container">
              <div v-for="rel in relationships" :key="rel.id" class="edge-item">
                <div class="edge-info">
                  <code>{{ rel.id }}</code>
                  <div class="edge-flow">
                    <strong>{{ rel.in }}</strong> ➔ <span class="badge">{{ rel.relation_type }}</span> ➔ <strong>{{
                      rel.out }}</strong>
                  </div>
                </div>
                <button class="btn-danger-sm" @click="handleDeleteEdge(rel.id!)">Delete</button>
              </div>
            </div>
          </div>
        </section>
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