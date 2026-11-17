<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue';
import cytoscape, { type Core, type Stylesheet } from 'cytoscape';
import { invoke } from '@tauri-apps/api/core';
import Icon from '../components/Icon.vue';
import { useTheme } from '../composables/useTheme';
import { useDb } from '../composables/useDb';

interface RawEdge {
  id: string;
  in: string;
  out: string;
  relation_type?: string;
}

const cyContainer = ref<HTMLDivElement | null>(null);
let cy: Core | null = null;

const layoutType = ref<'concentric' | 'grid' | 'cose'>('concentric');
const loading = ref(false);
const selectedElement = ref<any>(null);

const { activeTheme } = useTheme();
const { deleteEdge, deleteEntity, deletePerson, entityTypes, loadEntityTypes } = useDb();

function getStyles(): Stylesheet[] {
  const isDark = activeTheme.value === 'dark';
  return [
    {
      selector: 'node',
      style: {
        'label': 'data(label)',
        'color': isDark ? '#e2e8f0' : '#1a202c',
        'font-size': '11px',
        'text-valign': 'bottom',
        'text-margin-y': 5,
        'background-color': '#3182ce',
        'width': 28,
        'height': 28,
      },
    },
    {
      selector: 'edge',
      style: {
        'width': 2,
        'line-color': isDark ? '#4a5568' : '#cbd5e0',
        'target-arrow-color': isDark ? '#4a5568' : '#cbd5e0',
        'target-arrow-shape': 'triangle',
        'curve-style': 'bezier',
        'label': 'data(relation)',
        'font-size': '9px',
        'color': isDark ? '#a0aec0' : '#718096',
        'text-rotation': 'autorotate',
      },
    },
    {
      selector: ':selected',
      style: {
        'border-width': 3,
        'border-color': '#e53e3e',
        'line-color': '#e53e3e',
        'target-arrow-color': '#e53e3e',
      },
    },
  ];
}

async function loadGraphData() {
  if (!cyContainer.value) return;
  loading.value = true;

  try {
    const isTauri = '__TAURI_INTERNALS__' in window;
    let entities: any[] = [];
    let people: any[] = [];
    let edges: RawEdge[] = [];

    await loadEntityTypes();

    if (isTauri) {
      entities = await invoke('fetch_all_entities');
      people = await invoke('fetch_all_people');
      try {
        edges = await invoke('fetch_all_relationships');
      } catch (err) {
        console.error('Error fetching relationships:', err);
        edges = [];
      }
    }

    const typeSchemaMap = new Map(entityTypes.value.map(t => [t.name, t]));
    const cyElements: any[] = [];

    entities.forEach((e) => {
      const schema = typeSchemaMap.get(e.entity_type);
      cyElements.push({
        data: {
          id: e.id,
          label: e.name,
          type: 'Entity',
          subtype: e.entity_type,
          location: e.location || 'N/A',
          color: schema?.color || '#3182ce',
          shape: schema?.shape || 'ellipse',
        },
      });
    });

    people.forEach((p) => {
      cyElements.push({
        data: {
          id: p.id,
          label: p.name,
          type: 'Person',
          role: p.role,
          email: p.email || 'N/A',
          color: '#38a169',
          shape: 'rectangle',
        },
      });
    });

    edges.forEach((edge, index) => {
      if (edge.in && edge.out) {
        cyElements.push({
          data: {
            id: edge.id || `edge_${index}`,
            source: edge.in,
            target: edge.out,
            relation: edge.relation_type || 'LINKED',
            isEdge: true,
          },
        });
      }
    });

    if (cy) cy.destroy();

    cy = cytoscape({
      container: cyContainer.value,
      elements: cyElements,
      style: [
        {
          selector: 'node',
          style: {
            'label': 'data(label)',
            'color': activeTheme.value === 'dark' ? '#e2e8f0' : '#1a202c',
            'font-size': '11px',
            'text-valign': 'bottom',
            'text-margin-y': 5,
            'background-color': 'data(color)',
            'shape': 'data(shape)' as any,
            'width': 28,
            'height': 28,
          },
        },
        {
          selector: 'edge',
          style: {
            'width': 2,
            'line-color': activeTheme.value === 'dark' ? '#4a5568' : '#cbd5e0',
            'target-arrow-color': activeTheme.value === 'dark' ? '#4a5568' : '#cbd5e0',
            'target-arrow-shape': 'triangle',
            'curve-style': 'bezier',
            'label': 'data(relation)',
            'font-size': '9px',
            'color': activeTheme.value === 'dark' ? '#a0aec0' : '#718096',
            'text-rotation': 'autorotate',
          },
        },
        {
          selector: ':selected',
          style: {
            'border-width': 3,
            'border-color': '#e53e3e',
            'line-color': '#e53e3e',
            'target-arrow-color': '#e53e3e',
          },
        },
      ],
      layout: { name: layoutType.value, animate: true },
    });

    cy.on('tap', (evt) => {
      if (evt.target === cy) {
        selectedElement.value = null;
      } else {
        selectedElement.value = evt.target.data();
      }
    });
  } catch (err) {
    console.error('Failed to load Cytoscape graph data:', err);
  } finally {
    loading.value = false;
  }
}

async function handleDeleteSelected() {
  if (!selectedElement.value) return;
  const item = selectedElement.value;
  const isEdge = item.isEdge || item.relation;

  const confirmMsg = isEdge
    ? `Delete relationship edge ${item.id}?`
    : `Delete ${item.type} "${item.label}" (${item.id})?`;

  if (!confirm(confirmMsg)) return;

  try {
    if (isEdge) {
      await deleteEdge(item.id);
    } else if (item.type === 'Entity') {
      await deleteEntity(item.id);
    } else if (item.type === 'Person') {
      await deletePerson(item.id);
    }

    selectedElement.value = null;
    await loadGraphData();
  } catch (err) {
    alert(`Failed to delete item: ${err}`);
  }
}

function updateLayout() {
  if (cy) {
    cy.layout({ name: layoutType.value, animate: true }).run();
  }
}

watch(activeTheme, () => {
  if (cy) {
    cy.style(getStyles()).update();
  }
});

onMounted(() => {
  loadGraphData();
});

onUnmounted(() => {
  if (cy) cy.destroy();
});
</script>

<template>
  <div class="graph-workspace">
    <div class="graph-toolbar">
      <div class="toolbar-group">
        <Icon name="map" size="18" />
        <label>Layout:</label>
        <select v-model="layoutType" @change="updateLayout">
          <option value="concentric">Concentric</option>
          <option value="grid">Grid</option>
          <option value="cose">Force Directed (COSE)</option>
        </select>
        <button class="btn-refresh" @click="loadGraphData" :disabled="loading">
          {{ loading ? 'Loading...' : 'Refresh Graph' }}
        </button>
      </div>

      <div class="legend">
        <span class="legend-item"><span class="dot entity-dot"></span> Dynamic Entities</span>
        <span class="legend-item"><span class="dot person-dot"></span> People</span>
      </div>
    </div>

    <div class="graph-main">
      <div ref="cyContainer" class="cy-container"></div>

      <!-- Floating Overlay Inspector Card -->
      <transition name="fade">
        <aside v-if="selectedElement" class="inspector-card">
          <div class="card-header">
            <div class="card-title">
              <Icon :name="selectedElement.isEdge || selectedElement.relation ? 'relationships' : 'entities'"
                size="16" />
              <h4>{{ selectedElement.isEdge || selectedElement.relation ? 'Edge Details' : 'Node Details' }}</h4>
            </div>
            <button class="close-btn" @click="selectedElement = null">×</button>
          </div>

          <div class="card-body">
            <div class="field">
              <span class="label">Database ID</span>
              <code>{{ selectedElement.id }}</code>
            </div>

            <div v-if="selectedElement.label" class="field">
              <span class="label">Name</span>
              <strong>{{ selectedElement.label }}</strong>
            </div>

            <div v-if="selectedElement.subtype" class="field">
              <span class="label">Entity Type</span>
              <span class="badge">{{ selectedElement.subtype }}</span>
            </div>

            <div v-if="selectedElement.relation" class="field">
              <span class="label">Relationship</span>
              <span class="badge">{{ selectedElement.relation }}</span>
            </div>

            <div v-if="selectedElement.source && selectedElement.target" class="field">
              <span class="label">Link Flow</span>
              <code>{{ selectedElement.source }}</code> ➔ <code>{{ selectedElement.target }}</code>
            </div>
          </div>

          <div class="card-footer">
            <button class="btn-delete" @click="handleDeleteSelected">
              Delete {{ selectedElement.isEdge || selectedElement.relation ? 'Edge' : 'Node' }}
            </button>
          </div>
        </aside>
      </transition>
    </div>
  </div>
</template>

<style scoped>
.graph-workspace {
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
  gap: 0.75rem;
  overflow: hidden;
  box-sizing: border-box;
}

.graph-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  padding: 0.6rem 1rem;
  border-radius: 6px;
  flex-shrink: 0;
}

.toolbar-group {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  font-size: 0.9rem;
}

.btn-refresh {
  background: var(--bg-header);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  padding: 0.35rem 0.75rem;
  border-radius: 4px;
  cursor: pointer;
  font-size: 0.85rem;
}

.btn-refresh:hover {
  background: var(--accent-color);
  color: #fff;
}

.legend {
  display: flex;
  gap: 1rem;
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.legend-item {
  display: flex;
  align-items: center;
  gap: 0.4rem;
}

.dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
}

.entity-dot {
  background: #3182ce;
}

.person-dot {
  background: #38a169;
}

.graph-main {
  flex: 1;
  min-height: 0;
  position: relative;
  overflow: hidden;
  border-radius: 8px;
  border: 1px solid var(--border-color);
}

.cy-container {
  width: 100%;
  height: 100%;
  background: var(--bg-panel);
}

/* Floating Overlay Inspector Card */
.inspector-card {
  position: absolute;
  top: 1rem;
  right: 1rem;
  width: 300px;
  max-height: calc(100% - 2rem);
  background: rgba(26, 29, 36, 0.88);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
  z-index: 20;
  box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.4);
  overflow-y: auto;
}

[data-theme="light"] .inspector-card {
  background: rgba(255, 255, 255, 0.92);
}

.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--border-color);
  padding-bottom: 0.5rem;
}

.card-title {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--text-primary);
}

.card-title h4 {
  margin: 0;
  font-size: 0.95rem;
}

.close-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 1.2rem;
  cursor: pointer;
  line-height: 1;
}

.close-btn:hover {
  color: var(--text-primary);
}

.card-body {
  display: flex;
  flex-direction: column;
  gap: 0.65rem;
  font-size: 0.85rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}

.field .label {
  color: var(--text-secondary);
  font-size: 0.75rem;
}

.badge {
  background: var(--code-bg);
  color: var(--code-text);
  padding: 0.15rem 0.4rem;
  border-radius: 4px;
  font-size: 0.8rem;
  display: inline-block;
  width: fit-content;
}

.card-footer {
  border-top: 1px solid var(--border-color);
  padding-top: 0.75rem;
}

.btn-delete {
  width: 100%;
  background: #e53e3e;
  color: white;
  border: none;
  padding: 0.5rem;
  border-radius: 6px;
  font-weight: 600;
  font-size: 0.85rem;
  cursor: pointer;
  transition: background 0.15s ease;
}

.btn-delete:hover {
  background: #c53030;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}
</style>