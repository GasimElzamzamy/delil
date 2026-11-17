<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue';
import cytoscape, { type Core, type StylesheetJson } from 'cytoscape';
import { invoke } from '@tauri-apps/api/core';
import Icon from '../components/Icon.vue';
import { useTheme } from '../composables/useTheme';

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

function getStyles(): StylesheetJson {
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
      selector: 'node[type = "Entity"]',
      style: {
        'background-color': '#3182ce',
        'shape': 'ellipse',
      },
    },
    {
      selector: 'node[type = "Person"]',
      style: {
        'background-color': '#38a169',
        'shape': 'rectangle',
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

    if (isTauri) {
      entities = await invoke('fetch_all_entities');
      people = await invoke('fetch_all_people');
      try {
        edges = await invoke('fetch_all_relationships');
        console.log('Fetched Edges from SurrealDB:', edges);
      } catch (err) {
        console.error('Error fetching relationships:', err);
        edges = [];
      }
    }

    const cyElements: any[] = [];

    // Add Entity Nodes
    entities.forEach((e) => {
      cyElements.push({
        data: {
          id: e.id,
          label: e.name,
          type: 'Entity',
          subtype: e.entity_type,
          location: e.location || 'N/A',
        },
      });
    });

    // Add Person Nodes
    people.forEach((p) => {
      cyElements.push({
        data: {
          id: p.id,
          label: p.name,
          type: 'Person',
          role: p.role,
          email: p.email || 'N/A',
        },
      });
    });

    // Add Graph Edges
    edges.forEach((edge, index) => {
      if (edge.in && edge.out) {
        cyElements.push({
          data: {
            id: edge.id || `edge_${index}`,
            source: edge.in,  // From node record ID
            target: edge.out, // To node record ID
            relation: edge.relation_type || 'LINKED',
          },
        });
      }
    });

    if (cy) cy.destroy();

    cy = cytoscape({
      container: cyContainer.value,
      elements: cyElements,
      style: getStyles(),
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
        <span class="legend-item"><span class="dot entity-dot"></span> Entity (Blue)</span>
        <span class="legend-item"><span class="dot person-dot"></span> Person (Green)</span>
      </div>
    </div>

    <div class="graph-main">
      <div ref="cyContainer" class="cy-container"></div>

      <!-- Right Inspector Panel -->
      <aside v-if="selectedElement" class="inspector-panel">
        <div class="panel-header">
          <h4>Node Details</h4>
          <button class="close-btn" @click="selectedElement = null">×</button>
        </div>

        <div class="panel-body">
          <div class="field">
            <span class="label">ID:</span>
            <code>{{ selectedElement.id }}</code>
          </div>
          <div class="field">
            <span class="label">Name / Label:</span>
            <strong>{{ selectedElement.label }}</strong>
          </div>
          <div v-if="selectedElement.type" class="field">
            <span class="label">Type:</span>
            <span>{{ selectedElement.type }} ({{ selectedElement.subtype || selectedElement.role }})</span>
          </div>
          <div v-if="selectedElement.relation" class="field">
            <span class="label">Relationship:</span>
            <span>{{ selectedElement.relation }}</span>
          </div>
        </div>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.graph-workspace {
  display: flex;
  flex-direction: column;
  height: calc(100vh - 110px);
  gap: 0.75rem;
}

.graph-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  padding: 0.6rem 1rem;
  border-radius: 6px;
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

.entity-dot { background: #3182ce; }
.person-dot { background: #38a169; }

.graph-main {
  flex: 1;
  display: flex;
  position: relative;
  gap: 0.75rem;
}

.cy-container {
  flex: 1;
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  height: 100%;
}

.inspector-panel {
  width: 280px;
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--border-color);
  padding-bottom: 0.5rem;
}

.panel-header h4 {
  margin: 0;
  font-size: 0.95rem;
}

.close-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  font-size: 1.2rem;
  cursor: pointer;
}

.panel-body {
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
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
</style>