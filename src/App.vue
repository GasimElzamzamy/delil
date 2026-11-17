<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useDb } from './composables/useDb';
import Sidebar, { type TabType } from './components/Sidebar.vue';
import DashboardView from './views/DashboardView.vue';
import NetworkMapView from './views/NetworkMapView.vue';
import SettingsView from './views/SettingsView.vue';
import { useSchemaRegistry } from './composables/useSchemaRegistry';

const { validateLink } = useSchemaRegistry();

const { 
  entities, 
  people, 
  relationships, 
  loadEntities, 
  loadPeople, 
  loadRelationships, 
  addEntity, 
  addPerson, 
  linkNodes, 
  deleteEdge 
} = useDb();

const activeTab = ref<TabType>('dashboard');

// Entity Form State
const entityName = ref('');
const entityType = ref('Company');
const entityLocation = ref('');

// Person Form State
const personName = ref('');
const personRole = ref('');
const personEmail = ref('');

// Relationship Form State
const fromNodeId = ref('');
const toNodeId = ref('');
const relationType = ref('WORKS_AT');

async function handleDeleteEdge(edgeId: string) {
  if (confirm(`Are you sure you want to delete edge ${edgeId}?`)) {
    try {
      await deleteEdge(edgeId);
    } catch (err) {
      alert(`Failed to delete edge: ${err}`);
    }
  }
}

async function handleEntitySubmit() {
  if (!entityName.value) return;
  await addEntity(entityName.value, entityType.value, entityLocation.value);
  entityName.value = '';
  entityLocation.value = '';
}

async function handlePersonSubmit() {
  if (!personName.value) return;
  await addPerson(personName.value, personRole.value, personEmail.value);
  personName.value = '';
  personRole.value = '';
  personEmail.value = '';
}

async function handleRelationshipSubmit() {
  if (!fromNodeId.value || !toNodeId.value) return;

  // Determine source & target node types
  const sourceEntity = entities.value.find((e) => e.id === fromNodeId.value);
  const sourcePerson = people.value.find((p) => p.id === fromNodeId.value);
  const sourceType = sourceEntity ? sourceEntity.entity_type : sourcePerson ? 'Person' : '';

  const targetEntity = entities.value.find((e) => e.id === toNodeId.value);
  const targetPerson = people.value.find((p) => p.id === toNodeId.value);
  const targetType = targetEntity ? targetEntity.entity_type : targetPerson ? 'Person' : '';

  // Validate relationship rule
  const validation = validateLink(sourceType, targetType, relationType.value);
  if (!validation.valid) {
    alert(`Relationship Rejected: ${validation.reason}`);
    return;
  }

  try {
    await linkNodes(fromNodeId.value, toNodeId.value, relationType.value);
    alert(`Graph edge successfully created: ${fromNodeId.value} ➔ [${relationType.value}] ➔ ${toNodeId.value}`);
  } catch (err) {
    alert(`Failed to save edge: ${err}`);
  }
}

onMounted(() => {
  loadEntities();
  loadPeople();
  loadRelationships();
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
        <!-- DASHBOARD VIEW -->
        <DashboardView 
          v-if="activeTab === 'dashboard'" 
          :entity-count="entities.length" 
          :people-count="people.length"
          @navigate="(tab) => activeTab = tab as TabType"
        />

        <!-- NETWORK MAP VIEW -->
        <NetworkMapView v-if="activeTab === 'map'" />

        <!-- ENTITIES DIRECTORY -->
        <section v-if="activeTab === 'entities'" class="panel">
          <h3>Add Organization Node</h3>
          <form @submit.prevent="handleEntitySubmit" class="form">
            <input v-model="entityName" placeholder="Entity Name (e.g. Kocaeli University)" required />
            <select v-model="entityType">
              <option value="Government">Government Agency</option>
              <option value="University">University</option>
              <option value="Company">Private Company</option>
              <option value="NGO">NGO</option>
              <option value="ResearchCenter">Research Center</option>
            </select>
            <input v-model="entityLocation" placeholder="Location (e.g. Izmit / Kocaeli)" />
            <button type="submit">Save Entity</button>
          </form>

          <div class="list">
            <h4>Entities ({{ entities.length }})</h4>
            <ul>
              <li v-for="item in entities" :key="item.id">
                <code>{{ item.id }}</code> | <strong>{{ item.name }}</strong> ({{ item.entity_type }})
              </li>
            </ul>
          </div>
        </section>

        <!-- PEOPLE DIRECTORY -->
        <section v-if="activeTab === 'people'" class="panel">
          <h3>Add Person Node</h3>
          <form @submit.prevent="handlePersonSubmit" class="form">
            <input v-model="personName" placeholder="Full Name" required />
            <input v-model="personRole" placeholder="Role / Position (e.g. Procurement Lead)" required />
            <input v-model="personEmail" placeholder="Email Address" />
            <button type="submit">Save Person</button>
          </form>

          <div class="list">
            <h4>People ({{ people.length }})</h4>
            <ul>
              <li v-for="person in people" :key="person.id">
                <code>{{ person.id }}</code> | <strong>{{ person.name }}</strong> - {{ person.role }}
              </li>
            </ul>
          </div>
        </section>

        <!-- RELATIONSHIPS PANEL -->
        <section v-if="activeTab === 'relationships'" class="panel">
          <h3>Connect Nodes (Graph Edge)</h3>
          <form @submit.prevent="handleRelationshipSubmit" class="form">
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

            <label>Relationship Type:</label>
            <select v-model="relationType">
              <option value="WORKS_AT">WORKS_AT (Person -> Entity)</option>
              <option value="SUPPLIES_TO">SUPPLIES_TO (Entity -> Entity)</option>
              <option value="REGULATES">REGULATES (Gov -> Entity)</option>
              <option value="PARTNERS_WITH">PARTNERS_WITH (Entity -> Entity)</option>
              <option value="FUNDED_BY">FUNDED_BY (Entity -> Entity)</option>
              <option value="INTRODUCED_BY">INTRODUCED_BY (Person -> Person)</option>
            </select>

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

            <button type="submit">Create Graph Link</button>
          </form>

          <!-- Active Edges List -->
          <div class="list">
            <h4>Existing Graph Edges ({{ relationships.length }})</h4>
            <ul>
              <li v-for="rel in relationships" :key="rel.id" class="edge-item">
                <div>
                  <code>{{ rel.id }}</code>
                  <div>
                    <strong>{{ rel.in }}</strong> ➔ <span class="badge">{{ rel.relation_type }}</span> ➔ <strong>{{ rel.out }}</strong>
                  </div>
                </div>
                <button class="btn-danger" @click="handleDeleteEdge(rel.id!)">Delete</button>
              </li>
            </ul>
          </div>
        </section>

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
  overflow-y: auto;
}

.workspace-header {
  padding: 1.25rem 2rem;
  border-bottom: 1px solid var(--border-color);
  background-color: var(--bg-header);
}

.workspace-header h2 {
  margin: 0;
  font-size: 0.9rem;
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
}

.form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  margin-bottom: 2rem;
}

input, select {
  background: var(--bg-input);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  padding: 0.75rem;
  border-radius: 6px;
  font-size: 0.95rem;
}

input:focus, select:focus {
  outline: none;
  border-color: var(--accent-color);
}

button[type="submit"] {
  background: var(--accent-color);
  color: white;
  border: none;
  padding: 0.75rem;
  border-radius: 6px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s;
}

button[type="submit"]:hover {
  background: var(--accent-hover);
}

code {
  background: var(--code-bg);
  color: var(--code-text);
  padding: 0.2rem 0.5rem;
  border-radius: 4px;
  font-family: monospace;
}

.list ul {
  list-style: none;
  padding: 0;
}

.list li {
  padding: 0.75rem;
  border-bottom: 1px solid var(--border-color);
}
.edge-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem;
  border-bottom: 1px solid var(--border-color);
}

.badge {
  background: var(--code-bg);
  color: var(--code-text);
  padding: 0.15rem 0.4rem;
  border-radius: 4px;
  font-size: 0.8rem;
  font-weight: 600;
}

.btn-danger {
  background: #e53e3e;
  color: white;
  border: none;
  padding: 0.35rem 0.75rem;
  border-radius: 4px;
  cursor: pointer;
  font-size: 0.8rem;
}

.btn-danger:hover {
  background: #c53030;
}
</style>