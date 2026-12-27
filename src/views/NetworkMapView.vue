<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import cytoscape, { type Core, type Stylesheet } from 'cytoscape';
import { invoke } from '@tauri-apps/api/core';
import Icon from '../components/Icon.vue';
import { useTheme } from '../composables/useTheme';
import { useDb, type NodePosition } from '../composables/useDb';
import {
  useGraphSettings,
  type GraphLayoutType,
  type NodeLabelMode,
  type EdgeLabelMode,
} from '../composables/useGraphSettings';

interface RawEdge {
  id: string;
  in: string;
  out: string;
  relation_type?: string;
}

let cy: Core | null = null;
let saveTimer: ReturnType<typeof setTimeout> | null = null;

const cyContainer = ref<HTMLDivElement | null>(null);
const loading = ref(false);
const savingLayout = ref(false);
const hasUnsavedChanges = ref(false);
const selectedElement = ref<any>(null);
const hiddenTypes = ref<Set<string>>(new Set());
const hideUnconnected = ref(false);
const controlsOpen = ref(false);
const currentZoom = ref(1);

// Phase 3: Search, Relation Filters & Focus Mode
const searchQuery = ref('');
const searchInputRef = ref<HTMLInputElement | null>(null);
const searchOpen = ref(false);
const hiddenRelations = ref<Set<string>>(new Set());
const focusedNodeId = ref<string | null>(null);
const focusHops = ref<1 | 2>(1);
const indexedNodes = ref<{ id: string; label: string; typeLabel: string; color: string; searchText: string }[]>([]);

const trFold = (s: string) => s.toLocaleLowerCase('tr').trim();

const searchResults = computed(() => {
  const q = trFold(searchQuery.value);
  if (!q) return [];
  return indexedNodes.value.filter((n) => n.searchText.includes(q)).slice(0, 12);
});

const availableRelations = computed(() => {
  const set = new Set<string>();
  relationTypes.value.forEach((r) => set.add(r.name));
  if (cy) {
    cy.edges().forEach((e) => {
      const rel = e.data('relation');
      if (rel) set.add(rel);
    });
  }
  return Array.from(set).sort();
});


const { activeTheme } = useTheme();
const { graphSettings } = useGraphSettings();

const layoutType = ref<GraphLayoutType>(graphSettings.defaultLayout);
const nodeLabelMode = ref<NodeLabelMode>(graphSettings.defaultNodeLabelMode);
const edgeLabelMode = ref<EdgeLabelMode>(graphSettings.defaultEdgeLabelMode);

const {
  deleteEdge,
  deleteEntity,
  deletePerson,
  updateEntity,
  linkNodes,
  updateEdge,
  loadRelationships,
  formatFromTemplate,
  entityTypes,
  loadEntityTypes,
  relationTypes,
  loadRelationTypes,
  getEntityDisplayName,
  loadGraphPositions,
  saveGraphPositions,
} = useDb();


const legendItems = computed(() => {
  const items = entityTypes.value.map((t) => ({
    key: t.name,
    label: t.label,
    color: t.color || '#3182ce',
  }));
  items.push({ key: '__person__', label: 'People', color: '#38a169' });
  return items;
});

// Phase 4: Rich Inspector, Inline Node/Edge Editing & Quick Linking
const inspectorMode = ref<'view' | 'edit-node' | 'add-link' | 'edit-edge'>('view');
const editAttrs = ref<Record<string, any>>({});
const linkRelType = ref('');
const linkTargetQuery = ref('');
const linkTargetId = ref('');
const linkDirection = ref<'out' | 'in'>('out');
const editEdgeFrom = ref('');
const editEdgeTo = ref('');
const editEdgeRel = ref('');
const savingInspector = ref(false);

const selectedEntitySchema = computed(() => {
  if (!selectedElement.value || selectedElement.value.isEdge || selectedElement.value.type !== 'Entity') {
    return undefined;
  }
  return entityTypes.value.find((t) => t.name === selectedElement.value.subtype);
});

const displayAttributeRows = computed(() => {
  if (!selectedElement.value || selectedElement.value.isEdge) return [];
  const attrs = selectedElement.value.attributes || {};
  const schema = selectedEntitySchema.value;
  if (schema?.fields?.length) {
    return schema.fields
      .filter((f) => attrs[f.key] !== undefined && attrs[f.key] !== null && String(attrs[f.key]).trim() !== '')
      .map((f) => ({ key: f.key, label: f.label, value: String(attrs[f.key]) }));
  }
  return Object.entries(attrs)
    .filter(([, v]) => v !== undefined && v !== null && String(v).trim() !== '')
    .map(([k, v]) => ({ key: k, label: k, value: String(v) }));
});

const connectedNeighbors = computed(() => {
  if (!cy || !selectedElement.value || selectedElement.value.isEdge || selectedElement.value.relation) {
    return [];
  }
  const node = cy.getElementById(selectedElement.value.id);
  if (node.length === 0) return [];
  return node.connectedEdges().map((edge) => {
    const isOutgoing = edge.source().id() === node.id();
    const other = isOutgoing ? edge.target() : edge.source();
    return {
      edgeId: edge.id(),
      relation: edge.data('relation') || 'LINKED',
      direction: isOutgoing ? '→' : '←',
      neighborId: other.id(),
      neighborLabel: other.data('fullLabel') || other.data('displayLabel') || other.id(),
      color: other.data('color') || '#3182ce',
    };
  });
});

const linkTargetCandidates = computed(() => {
  const q = trFold(linkTargetQuery.value);
  const currentId = selectedElement.value?.id;
  return indexedNodes.value
    .filter((n) => n.id !== currentId && (!q || n.searchText.includes(q)))
    .slice(0, 10);
});

// Reset inspector mode whenever selection changes
watch(selectedElement, () => {
  inspectorMode.value = 'view';
});

function refreshSearchIndex() {
  if (!cy) return;
  indexedNodes.value = cy.nodes().map((n) => {
    const d = n.data();
    const attrText = d.attributes ? Object.values(d.attributes).join(' ') : '';
    return {
      id: d.id,
      label: d.fullLabel || d.displayLabel,
      typeLabel: d.subtype || d.type,
      color: d.color,
      searchText: trFold(`${d.fullLabel || ''} ${d.id} ${d.subtype || ''} ${attrText}`),
    };
  });
}

function updateNodeDegree(nodeId: string) {
  if (!cy) return;
  const n = cy.getElementById(nodeId);
  if (n.length === 0) return;
  const deg = n.connectedEdges().length;
  const size = graphSettings.scaleByDegree ? Math.min(54, 28 + deg * 3.5) : 30;
  n.data('degree', deg);
  n.data('size', size);
}

function startEditNode() {
  if (!selectedElement.value || selectedElement.value.type !== 'Entity') return;
  editAttrs.value = { ...(selectedElement.value.attributes || {}) };
  inspectorMode.value = 'edit-node';
}

async function handleSaveNodeEdit() {
  if (!cy || !selectedElement.value || !selectedEntitySchema.value) return;
  const schema = selectedEntitySchema.value;

  for (const field of schema.fields) {
    if (field.required && !editAttrs.value[field.key] && editAttrs.value[field.key] !== 0) {
      alert(`Required field missing: "${field.label}" is mandatory.`);
      return;
    }
  }

  savingInspector.value = true;
  try {
    const derivedName = formatFromTemplate(schema, editAttrs.value, schema.label);
    const id = selectedElement.value.id;
    await updateEntity(id, derivedName, schema.name, editAttrs.value);

    const node = cy.getElementById(id);
    if (node.length > 0) {
      const compactLabel = derivedName.length > 22 ? `${derivedName.slice(0, 20)}…` : derivedName;
      node.data('fullLabel', derivedName);
      node.data('compactLabel', compactLabel);
      node.data('displayLabel', nodeLabelMode.value === 'full' ? derivedName : compactLabel);
      node.data('attributes', { ...editAttrs.value });
      selectedElement.value = node.data();
    }

    refreshSearchIndex();
    inspectorMode.value = 'view';
  } catch (err) {
    alert(`Failed to update node: ${err}`);
  } finally {
    savingInspector.value = false;
  }
}

function startAddLink() {
  linkRelType.value = relationTypes.value[0]?.name || '';
  linkTargetQuery.value = '';
  linkTargetId.value = '';
  linkDirection.value = 'out';
  inspectorMode.value = 'add-link';
}

async function handleCreateLink() {
  if (!cy || !selectedElement.value || !linkTargetId.value || !linkRelType.value) return;
  const fromId = linkDirection.value === 'out' ? selectedElement.value.id : linkTargetId.value;
  const toId = linkDirection.value === 'out' ? linkTargetId.value : selectedElement.value.id;

  savingInspector.value = true;
  try {
    await linkNodes(fromId, toId, linkRelType.value);
    const allEdges = await loadRelationships();
    const created = allEdges.find(
      (e) => e.in === fromId && e.out === toId && e.relation_type === linkRelType.value
    );

    const newEdgeId = created?.id || `edge_${Date.now()}`;
    if (cy.getElementById(newEdgeId).length === 0) {
      cy.add({
        group: 'edges',
        data: {
          id: newEdgeId,
          source: fromId,
          target: toId,
          relation: linkRelType.value,
          labelOffsetY: -10,
          isEdge: true,
        },
      });
    }

    updateNodeDegree(fromId);
    updateNodeDegree(toId);
    applyFilters();

    const activeNode = cy.getElementById(selectedElement.value.id);
    if (activeNode.length > 0) {
      selectedElement.value = activeNode.data();
      highlightNeighborhood(activeNode);
    }

    inspectorMode.value = 'view';
  } catch (err) {
    alert(`Failed to create link: ${err}`);
  } finally {
    savingInspector.value = false;
  }
}

function startEditEdge() {
  if (!selectedElement.value) return;
  editEdgeFrom.value = selectedElement.value.source;
  editEdgeTo.value = selectedElement.value.target;
  editEdgeRel.value = selectedElement.value.relation;
  inspectorMode.value = 'edit-edge';
}

function swapEditEdgeDirection() {
  const tmp = editEdgeFrom.value;
  editEdgeFrom.value = editEdgeTo.value;
  editEdgeTo.value = tmp;
}

async function handleSaveEdgeEdit() {
  if (!cy || !selectedElement.value) return;
  const oldId = selectedElement.value.id;
  const oldFrom = selectedElement.value.source;
  const oldTo = selectedElement.value.target;

  savingInspector.value = true;
  try {
    await updateEdge(oldId, editEdgeFrom.value, editEdgeTo.value, editEdgeRel.value);
    const allEdges = await loadRelationships();
    const updated = allEdges.find(
      (e) =>
        e.in === editEdgeFrom.value &&
        e.out === editEdgeTo.value &&
        e.relation_type === editEdgeRel.value
    );

    const nextEdgeId = updated?.id || `edge_${Date.now()}`;
    cy.getElementById(oldId).remove();
    const added = cy.add({
      group: 'edges',
      data: {
        id: nextEdgeId,
        source: editEdgeFrom.value,
        target: editEdgeTo.value,
        relation: editEdgeRel.value,
        labelOffsetY: -10,
        isEdge: true,
      },
    });

    updateNodeDegree(oldFrom);
    updateNodeDegree(oldTo);
    updateNodeDegree(editEdgeFrom.value);
    updateNodeDegree(editEdgeTo.value);
    applyFilters();

    added.select();
    selectedElement.value = added.data();
    clearHighlight();
    added.addClass('highlighted');
    inspectorMode.value = 'view';
  } catch (err) {
    alert(`Failed to update relationship: ${err}`);
  } finally {
    savingInspector.value = false;
  }
}

function getLayoutOptions(name: GraphLayoutType) {
  const spacingMap = {
    compact: { repulsion: 4500, edgeLen: 110, spacingFactor: 1.0, padding: 30 },
    balanced: { repulsion: 12000, edgeLen: 170, spacingFactor: 1.5, padding: 50 },
    spread: { repulsion: 22000, edgeLen: 240, spacingFactor: 2.0, padding: 70 },
  };
  const s = spacingMap[graphSettings.layoutSpacing];

  if (name === 'cose') {
    return {
      name: 'cose',
      animate: true,
      animationDuration: 450,
      nodeRepulsion: () => s.repulsion,
      idealEdgeLength: () => s.edgeLen,
      nodeOverlap: 28,
      gravity: 0.2,
      padding: s.padding,
    } as any;
  }
  if (name === 'concentric') {
    return {
      name: 'concentric',
      animate: true,
      animationDuration: 400,
      avoidOverlap: true,
      spacingFactor: s.spacingFactor,
      minNodeSpacing: 60,
      padding: s.padding,
    } as any;
  }
  return {
    name: 'grid',
    animate: true,
    animationDuration: 350,
    avoidOverlap: true,
    spacingFactor: s.spacingFactor,
    padding: s.padding,
  } as any;
}

function getStyles(): Stylesheet[] {
  const isDark = activeTheme.value === 'dark';
  const textColor = isDark ? '#e2e8f0' : '#1a202c';
  const edgeColor = isDark ? '#4a5568' : '#cbd5e0';
  const edgeTextColor = isDark ? '#e2e8f0' : '#2d3748';
  const bgHalo = isDark ? '#1a202c' : '#ffffff';
  const haloBorder = isDark ? 'rgba(255,255,255,0.12)' : 'rgba(0,0,0,0.12)';
  const showAlwaysEdgeLabels = edgeLabelMode.value === 'always' && currentZoom.value >= 0.65;

  return [
    {
      selector: 'node',
      style: {
        label: nodeLabelMode.value === 'hover' ? '' : 'data(displayLabel)',
        'text-wrap': 'wrap',
        'text-max-width': '130px',
        color: textColor,
        'font-size': '11px',
        'text-valign': 'bottom',
        'text-margin-y': 6,
        'text-background-color': bgHalo,
        'text-background-opacity': 0.82,
        'text-background-padding': '2px',
        'text-background-shape': 'roundrectangle',
        'background-color': 'data(color)',
        shape: 'data(shape)' as any,
        width: 'data(size)',
        height: 'data(size)',
        'border-width': 1.5,
        'border-color': isDark ? 'rgba(255,255,255,0.22)' : 'rgba(0,0,0,0.14)',
        transition: 'opacity 0.18s ease',
      } as any,
    },
    {
      selector: 'node.hovered, node:selected',
      style: {
        label: 'data(fullLabel)',
        'z-index': 999,
      },
    },
    {
      selector: 'edge',
      style: {
        width: 1.8,
        'line-color': edgeColor,
        'target-arrow-color': edgeColor,
        'target-arrow-shape': 'triangle',
        'arrow-scale': 0.9,
        'curve-style': 'bezier',
        'control-point-step-size': 60,
        'edge-distances': 'node-position',
        label: showAlwaysEdgeLabels ? 'data(relation)' : '',
        'font-size': '9px',
        color: edgeTextColor,
        'text-rotation': 'autorotate',
        'text-margin-y': 'data(labelOffsetY)' as any,
        'text-background-color': bgHalo,
        'text-background-opacity': 0.94,
        'text-background-padding': '3px',
        'text-background-shape': 'roundrectangle',
        'text-border-width': 1,
        'text-border-color': haloBorder,
        'text-border-opacity': 1,
        transition: 'opacity 0.18s ease',
      } as any,
    },
    {
      selector: 'edge.hovered, edge:selected, edge.highlighted',
      style: {
        label: edgeLabelMode.value === 'hidden' ? '' : 'data(relation)',
        width: 2.6,
        'z-index': 998,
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
    {
      selector: '.highlighted',
      style: {
        opacity: 1,
        'border-width': 2.5,
        'border-color': '#3182ce',
        'line-color': '#3182ce',
        'target-arrow-color': '#3182ce',
      },
    },
    {
      selector: '.dimmed',
      style: {
        opacity: 0.14,
      },
    },
    {
      selector: '.hidden-type, .hidden-isolated, .hidden-relation, .hidden-focus',
      style: {
        display: 'none',
      },
    },
  ];
}

function applyNodeLabels() {
  if (!cy) return;
  cy.batch(() => {
    cy!.nodes().forEach((node) => {
      const displayLabel =
        nodeLabelMode.value === 'full' ? node.data('fullLabel') : node.data('compactLabel');
      node.data('displayLabel', displayLabel);
    });
  });
  cy.style(getStyles()).update();
}

function applyEdgeLabels() {
  if (!cy) return;
  cy.style(getStyles()).update();
}

function applyFilters() {
  if (!cy) return;

  let focusKeepIds: Set<string> | null = null;
  if (focusedNodeId.value) {
    const startNode = cy.getElementById(focusedNodeId.value);
    if (startNode.length > 0) {
      let frontier = startNode;
      for (let i = 0; i < focusHops.value; i++) {
        frontier = frontier.closedNeighborhood();
      }
      focusKeepIds = new Set(frontier.nodes().map((n) => n.id()));
    } else {
      focusedNodeId.value = null;
    }
  }

  cy.batch(() => {
    // 1. Relation filters
    cy!.edges().forEach((e) => {
      const rel = e.data('relation') || '';
      if (hiddenRelations.value.has(rel)) e.addClass('hidden-relation');
      else e.removeClass('hidden-relation');
    });

    // 2. Node type, isolated, and focus filters
    cy!.nodes().forEach((n) => {
      const typeKey = n.data('type') === 'Person' ? '__person__' : n.data('subtype');
      if (hiddenTypes.value.has(typeKey)) n.addClass('hidden-type');
      else n.removeClass('hidden-type');

      if (focusKeepIds && !focusKeepIds.has(n.id())) n.addClass('hidden-focus');
      else n.removeClass('hidden-focus');

      if (hideUnconnected.value) {
        const visibleDegree = n.connectedEdges(':not(.hidden-relation)').length;
        if (visibleDegree === 0) n.addClass('hidden-isolated');
        else n.removeClass('hidden-isolated');
      } else {
        n.removeClass('hidden-isolated');
      }
    });
  });
}

function toggleRelationVisibility(relName: string) {
  const next = new Set(hiddenRelations.value);
  if (next.has(relName)) next.delete(relName);
  else next.add(relName);
  hiddenRelations.value = next;
  applyFilters();
}

function jumpToNode(nodeId: string) {
  if (!cy) return;
  const node = cy.getElementById(nodeId);
  if (node.length === 0) return;

  // Ensure the jumped-to node is visible
  node.removeClass('hidden-type hidden-isolated hidden-focus');
  cy.elements().unselect();
  node.select();
  selectedElement.value = node.data();
  highlightNeighborhood(node);

  cy.animate({
    center: { eles: node },
    zoom: Math.max(cy.zoom(), 1.1),
    duration: 380,
  });

  searchOpen.value = false;
  searchQuery.value = '';
}

function focusSelectedNeighborhood(hops: 1 | 2) {
  if (!selectedElement.value || selectedElement.value.isEdge || !cy) return;
  focusedNodeId.value = selectedElement.value.id;
  focusHops.value = hops;
  applyFilters();
  fitGraph();
}

function exitFocusMode() {
  focusedNodeId.value = null;
  applyFilters();
  fitGraph();
}

function handleKeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
    e.preventDefault();
    searchInputRef.value?.focus();
    searchOpen.value = true;
  } else if (e.key === 'Escape') {
    if (searchOpen.value) {
      searchOpen.value = false;
    } else if (focusedNodeId.value) {
      exitFocusMode();
    } else if (selectedElement.value) {
      selectedElement.value = null;
      clearHighlight();
      cy?.elements().unselect();
    }
  }
}

function toggleTypeVisibility(key: string) {
  const next = new Set(hiddenTypes.value);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  hiddenTypes.value = next;
  applyFilters();
}

function toggleHideUnconnected() {
  hideUnconnected.value = !hideUnconnected.value;
  applyFilters();
  if (cy) cy.fit(cy.elements(':visible'), 50);
}

function clearHighlight() {
  if (!cy) return;
  cy.elements().removeClass('dimmed highlighted');
}

function highlightNeighborhood(node: any) {
  if (!cy) return;
  const neighborhood = node.closedNeighborhood();
  cy.elements().addClass('dimmed').removeClass('highlighted');
  neighborhood.removeClass('dimmed').addClass('highlighted');
}

function collectCurrentPositions(): Record<string, NodePosition> {
  const positions: Record<string, NodePosition> = {};
  if (!cy) return positions;
  cy.nodes().forEach((node) => {
    const pos = node.position();
    positions[node.id()] = {
      x: Math.round(pos.x * 100) / 100,
      y: Math.round(pos.y * 100) / 100,
    };
  });
  return positions;
}

async function handleSavePositions() {
  if (!cy || savingLayout.value) return;
  savingLayout.value = true;
  try {
    await saveGraphPositions(collectCurrentPositions());
    hasUnsavedChanges.value = false;
  } catch (err) {
    alert(`Failed to save layout positions: ${err}`);
  } finally {
    savingLayout.value = false;
  }
}

function scheduleAutoSave() {
  hasUnsavedChanges.value = true;
  if (!graphSettings.autoSavePositions) return;
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    handleSavePositions();
  }, 600);
}

function rerunLayout() {
  if (!cy) return;
  cy.layout(getLayoutOptions(layoutType.value)).run();
  scheduleAutoSave();
}

function zoomIn() {
  if (!cy) return;
  cy.zoom({ level: cy.zoom() * 1.25, renderedPosition: { x: cy.width() / 2, y: cy.height() / 2 } });
}

function zoomOut() {
  if (!cy) return;
  cy.zoom({ level: cy.zoom() * 0.8, renderedPosition: { x: cy.width() / 2, y: cy.height() / 2 } });
}

function fitGraph() {
  if (!cy) return;
  const visible = cy.elements(':visible');
  cy.fit(visible.length > 0 ? visible : undefined, 50);
}

async function loadGraphData() {
  if (!cyContainer.value) return;
  loading.value = true;

  try {
    const isTauri = '__TAURI_INTERNALS__' in window;
    let entities: any[] = [];
    let people: any[] = [];
    let edges: RawEdge[] = [];
    let savedPositions: Record<string, NodePosition> = {};

    await Promise.all([loadEntityTypes(), loadRelationTypes()]);

    if (isTauri) {
      [entities, people, edges, savedPositions] = await Promise.all([
        invoke<any[]>('fetch_all_entities'),
        invoke<any[]>('fetch_all_people'),
        invoke<RawEdge[]>('fetch_all_relationships').catch(() => []),
        loadGraphPositions(),
      ]);
    }

    const degreeMap = new Map<string, number>();
    const pairCount = new Map<string, number>();
    const pairSeen = new Map<string, number>();

    for (const edge of edges) {
      if (edge.in) degreeMap.set(edge.in, (degreeMap.get(edge.in) || 0) + 1);
      if (edge.out) degreeMap.set(edge.out, (degreeMap.get(edge.out) || 0) + 1);
      if (edge.in && edge.out) {
        const pairKey = [edge.in, edge.out].sort().join('||');
        pairCount.set(pairKey, (pairCount.get(pairKey) || 0) + 1);
      }
    }

    const typeSchemaMap = new Map(entityTypes.value.map((t) => [t.name, t]));
    const cyElements: any[] = [];
    let positionedCount = 0;

    entities.forEach((e) => {
      const schema = typeSchemaMap.get(e.entity_type);
      const fullLabel = getEntityDisplayName(e);
      const compactLabel = fullLabel.length > 22 ? `${fullLabel.slice(0, 20)}…` : fullLabel;
      const deg = degreeMap.get(e.id) || 0;
      const size = graphSettings.scaleByDegree ? Math.min(54, 28 + deg * 3.5) : 30;
      const saved = savedPositions[e.id];
      if (saved) positionedCount++;

      cyElements.push({
        data: {
          id: e.id,
          displayLabel: nodeLabelMode.value === 'full' ? fullLabel : compactLabel,
          fullLabel,
          compactLabel,
          type: 'Entity',
          subtype: e.entity_type,
          attributes: e.attributes || {},
          color: schema?.color || '#3182ce',
          shape: schema?.shape || 'ellipse',
          size,
          degree: deg,
        },
        ...(saved ? { position: { x: saved.x, y: saved.y } } : {}),
      });
    });

    people.forEach((p) => {
      const deg = degreeMap.get(p.id) || 0;
      const size = graphSettings.scaleByDegree ? Math.min(48, 28 + deg * 3) : 28;
      const saved = savedPositions[p.id];
      if (saved) positionedCount++;

      cyElements.push({
        data: {
          id: p.id,
          displayLabel: p.name,
          fullLabel: p.name,
          compactLabel: p.name.length > 22 ? `${p.name.slice(0, 20)}…` : p.name,
          type: 'Person',
          role: p.role,
          email: p.email || 'N/A',
          color: '#38a169',
          shape: 'rectangle',
          size,
          degree: deg,
        },
        ...(saved ? { position: { x: saved.x, y: saved.y } } : {}),
      });
    });

    indexedNodes.value = cyElements
      .filter((el) => !el.data.isEdge)
      .map((el) => {
        const attrText = el.data.attributes ? Object.values(el.data.attributes).join(' ') : '';
        return {
          id: el.data.id,
          label: el.data.fullLabel || el.data.displayLabel,
          typeLabel: el.data.subtype || el.data.type,
          color: el.data.color,
          searchText: trFold(`${el.data.fullLabel || ''} ${el.data.id} ${el.data.subtype || ''} ${attrText}`),
        };
      });

    edges.forEach((edge, index) => {
      if (edge.in && edge.out) {
        const pairKey = [edge.in, edge.out].sort().join('||');
        const total = pairCount.get(pairKey) || 1;
        const seen = pairSeen.get(pairKey) || 0;
        pairSeen.set(pairKey, seen + 1);
        // Stagger parallel edge labels vertically so they never collide
        const labelOffsetY = total > 1 ? (seen - (total - 1) / 2) * 16 : -10;

        cyElements.push({
          data: {
            id: edge.id || `edge_${index}`,
            source: edge.in,
            target: edge.out,
            relation: edge.relation_type || 'LINKED',
            labelOffsetY,
            isEdge: true,
          },
        });
      }
    });

    if (cy) cy.destroy();

    const usePreset = positionedCount > 0;

    cy = cytoscape({
      container: cyContainer.value,
      elements: cyElements,
      style: getStyles(),
      layout: usePreset
        ? ({ name: 'preset', fit: true, padding: 50 } as any)
        : getLayoutOptions(layoutType.value),
    });

    currentZoom.value = cy.zoom();
    hasUnsavedChanges.value = false;
    applyFilters();

    let wasAboveThreshold = currentZoom.value >= 0.65;
    cy.on('zoom', () => {
      if (!cy) return;
      currentZoom.value = cy.zoom();
      const nowAbove = currentZoom.value >= 0.65;
      if (nowAbove !== wasAboveThreshold && edgeLabelMode.value === 'always') {
        wasAboveThreshold = nowAbove;
        cy.style(getStyles()).update();
      }
    });

    cy.on('tap', (evt) => {
      if (evt.target === cy) {
        selectedElement.value = null;
        clearHighlight();
      } else if (evt.target.isNode()) {
        selectedElement.value = evt.target.data();
        highlightNeighborhood(evt.target);
      } else {
        selectedElement.value = evt.target.data();
        clearHighlight();
        evt.target.addClass('highlighted');
      }
    });

    cy.on('mouseover', 'node, edge', (evt) => {
      evt.target.addClass('hovered');
    });
    cy.on('mouseout', 'node, edge', (evt) => {
      evt.target.removeClass('hovered');
    });

    cy.on('dragfree', 'node', () => {
      scheduleAutoSave();
    });
  } catch (err) {
    console.error('Failed to load Cytoscape graph data:', err);
  } finally {
    loading.value = false;
  }
}

async function handleDeleteSelected() {
  if (!selectedElement.value || !cy) return;
  const item = selectedElement.value;
  const isEdge = item.isEdge || item.relation;

  const confirmMsg = isEdge
    ? `Delete relationship edge ${item.id}?`
    : `Delete ${item.type} "${item.fullLabel || item.label}" (${item.id})?`;

  if (!confirm(confirmMsg)) return;

  try {
    if (isEdge) {
      await deleteEdge(item.id);
    } else if (item.type === 'Entity') {
      await deleteEntity(item.id);
    } else if (item.type === 'Person') {
      await deletePerson(item.id);
    }

    cy.getElementById(item.id).remove();
    selectedElement.value = null;
    clearHighlight();
  } catch (err) {
    alert(`Failed to delete item: ${err}`);
  }
}

watch(activeTheme, () => {
  if (cy) cy.style(getStyles()).update();
});

onMounted(() => {
  window.addEventListener('keydown', handleKeydown);
  loadGraphData();
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
  if (saveTimer) clearTimeout(saveTimer);
  if (cy) cy.destroy();
});
</script>

<template>
  <div class="graph-workspace">
    <!-- Full-canvas map viewer -->
    <div ref="cyContainer" class="cy-container"></div>

    <!-- Floating Top-Left Toggle Pill + Collapsible Controls Popover -->
    <div class="floating-controls">
      <div class="control-pills">
        <!-- Search Pill -->
        <div class="search-pill-wrap">
          <input ref="searchInputRef" v-model="searchQuery" type="text" class="search-pill-input"
            placeholder="Search nodes… (Ctrl+F)" @focus="searchOpen = true"
            @keydown.enter.prevent="searchResults.length > 0 && jumpToNode(searchResults[0].id)" />
          <div v-if="searchOpen && searchQuery.trim()" class="search-dropdown">
            <button v-for="item in searchResults" :key="item.id" type="button" class="search-result-item"
              @click="jumpToNode(item.id)">
              <span class="dot" :style="{ backgroundColor: item.color }"></span>
              <span class="res-label">{{ item.label }}</span>
              <span class="res-type">{{ item.typeLabel }}</span>
            </button>
            <div v-if="searchResults.length === 0" class="search-empty">No matching nodes</div>
          </div>
        </div>

        <button v-if="focusedNodeId" type="button" class="pill-btn save-pill" @click="exitFocusMode">
          Exit Focus ({{ focusHops }}-hop) ×
        </button>

        <button type="button" class="pill-btn" :class="{ active: controlsOpen }" @click="controlsOpen = !controlsOpen">
          <Icon name="map" size="15" />
          <span>Controls</span>
        </button>

        <button type="button" class="pill-btn" :class="{ active: hideUnconnected }" @click="toggleHideUnconnected"
          title="Hide nodes with zero relationships">
          <span>{{ hideUnconnected ? 'Showing Connected' : 'Hide Unconnected' }}</span>
        </button>

        <button v-if="hasUnsavedChanges" type="button" class="pill-btn save-pill" @click="handleSavePositions"
          :disabled="savingLayout">
          {{ savingLayout ? 'Saving…' : 'Save Layout*' }}
        </button>
      </div>

      <transition name="fade">
        <div v-if="controlsOpen" class="controls-popover">
          <div class="popover-row">
            <label>Layout</label>
            <select v-model="layoutType" @change="rerunLayout">
              <option value="cose">Force Directed</option>
              <option value="concentric">Concentric</option>
              <option value="grid">Grid</option>
            </select>
          </div>

          <div class="popover-row">
            <label>Node Labels</label>
            <select v-model="nodeLabelMode" @change="applyNodeLabels">
              <option value="compact">Compact</option>
              <option value="full">Full</option>
              <option value="hover">Hover Only</option>
            </select>
          </div>

          <div class="popover-row">
            <label>Edge Labels</label>
            <select v-model="edgeLabelMode" @change="applyEdgeLabels">
              <option value="hover">Hover Only</option>
              <option value="always">Always (zoom ≥ 65%)</option>
              <option value="hidden">Hidden</option>
            </select>
          </div>

          <div class="popover-actions">
            <button type="button" class="btn-refresh" @click="rerunLayout">Re-run Layout</button>
            <button type="button" class="btn-refresh" @click="handleSavePositions" :disabled="savingLayout">
              {{ savingLayout ? 'Saving…' : 'Save Layout' }}
            </button>
            <button type="button" class="btn-refresh" @click="loadGraphData" :disabled="loading">
              {{ loading ? 'Loading…' : 'Refresh' }}
            </button>
          </div>

          <div class="popover-divider"></div>

          <div class="legend">
            <button v-for="item in legendItems" :key="item.key" type="button" class="legend-item"
              :class="{ 'legend-hidden': hiddenTypes.has(item.key) }" @click="toggleTypeVisibility(item.key)"
              title="Click to show/hide">
              <span class="dot" :style="{ backgroundColor: item.color }"></span>
              {{ item.label }}
            </button>
          </div>
          <template v-if="availableRelations.length > 0">
            <div class="popover-divider"></div>
            <span class="popover-sublabel">Relation Filters</span>
            <div class="legend">
              <button v-for="rel in availableRelations" :key="rel" type="button" class="legend-item"
                :class="{ 'legend-hidden': hiddenRelations.has(rel) }" @click="toggleRelationVisibility(rel)"
                title="Click to show/hide relation">
                {{ rel }}
              </button>
            </div>
          </template>
        </div>
      </transition>
    </div>

    <!-- Floating Bottom-Left Zoom & Fit Controls -->
    <div class="canvas-controls">
      <button type="button" @click="zoomIn" title="Zoom In">+</button>
      <button type="button" @click="zoomOut" title="Zoom Out">−</button>
      <button type="button" @click="fitGraph" title="Fit Graph to Screen">Fit</button>
    </div>

    <!-- Floating Right Inspector Card -->
    <transition name="fade">
      <aside v-if="selectedElement" class="inspector-card">
        <div class="card-header">
          <div class="card-title">
            <Icon :name="selectedElement.isEdge || selectedElement.relation ? 'relationships' : 'entities'" size="16" />
            <h4>
              {{
                inspectorMode === 'edit-node'
                  ? 'Edit Node'
                  : inspectorMode === 'add-link'
                    ? 'Add Relationship'
                    : inspectorMode === 'edit-edge'
                      ? 'Edit Relationship'
                      : selectedElement.isEdge || selectedElement.relation
                        ? 'Edge Details'
                        : 'Node Details'
              }}
            </h4>
          </div>
          <button class="close-btn" @click="selectedElement = null; clearHighlight();">×</button>
        </div>

        <!-- VIEW MODE -->
        <template v-if="inspectorMode === 'view'">
          <div class="card-body">
            <div v-if="selectedElement.fullLabel || selectedElement.label" class="field">
              <span class="label">Name</span>
              <strong>{{ selectedElement.fullLabel || selectedElement.label }}</strong>
            </div>

            <div v-if="selectedElement.subtype" class="field">
              <span class="label">Entity Type</span>
              <span class="badge">{{ selectedElement.subtype }}</span>
            </div>

            <div v-if="selectedElement.type === 'Person'" class="field">
              <span class="label">Role / Email</span>
              <span>{{ selectedElement.role }} — {{ selectedElement.email }}</span>
            </div>

            <div v-if="selectedElement.degree !== undefined" class="field">
              <span class="label">Connections</span>
              <strong>{{ selectedElement.degree }}</strong>
            </div>

            <div v-if="selectedElement.relation" class="field">
              <span class="label">Relationship</span>
              <span class="badge">{{ selectedElement.relation }}</span>
            </div>

            <div v-if="selectedElement.source && selectedElement.target" class="field">
              <span class="label">Link Flow</span>
              <code>{{ selectedElement.source }}</code> ➔ <code>{{ selectedElement.target }}</code>
            </div>

            <!-- Entity Attributes -->
            <div v-if="displayAttributeRows.length > 0" class="inspector-section">
              <span class="section-label">Attributes</span>
              <div v-for="row in displayAttributeRows" :key="row.key" class="attr-kv">
                <span class="attr-k">{{ row.label }}</span>
                <span class="attr-v">{{ row.value }}</span>
              </div>
            </div>

            <!-- Clickable Connected Neighbors -->
            <div v-if="connectedNeighbors.length > 0" class="inspector-section">
              <span class="section-label">Connected Nodes ({{ connectedNeighbors.length }})</span>
              <div class="neighbor-list">
                <button v-for="n in connectedNeighbors" :key="n.edgeId" type="button" class="neighbor-item"
                  @click="jumpToNode(n.neighborId)">
                  <span class="dot" :style="{ backgroundColor: n.color }"></span>
                  <span class="neighbor-name">{{ n.neighborLabel }}</span>
                  <span class="neighbor-rel">{{ n.direction }} {{ n.relation }}</span>
                </button>
              </div>
            </div>
          </div>

          <div class="card-footer">
            <!-- Node actions -->
            <div v-if="!selectedElement.isEdge && !selectedElement.relation" class="focus-actions">
              <button v-if="selectedElement.type === 'Entity'" type="button" class="btn-refresh" @click="startEditNode">
                Edit Node
              </button>
              <button type="button" class="btn-refresh" @click="startAddLink">
                + Link
              </button>
              <button type="button" class="btn-refresh" @click="focusSelectedNeighborhood(1)">
                Focus 1-hop
              </button>
              <button type="button" class="btn-refresh" @click="focusSelectedNeighborhood(2)">
                Focus 2-hop
              </button>
              <button v-if="focusedNodeId" type="button" class="btn-refresh" @click="exitFocusMode">
                Show All
              </button>
            </div>

            <!-- Edge actions -->
            <div v-else class="focus-actions">
              <button type="button" class="btn-refresh" @click="startEditEdge">
                Edit Relationship
              </button>
            </div>

            <button class="btn-delete" @click="handleDeleteSelected">
              Delete {{ selectedElement.isEdge || selectedElement.relation ? 'Edge' : 'Node' }}
            </button>
          </div>
        </template>

        <!-- EDIT NODE FORM -->
        <form v-else-if="inspectorMode === 'edit-node' && selectedEntitySchema" class="card-body"
          @submit.prevent="handleSaveNodeEdit">
          <div v-for="field in selectedEntitySchema.fields" :key="field.key" class="field">
            <label class="label">{{ field.label }} {{ field.required ? '*' : '' }}</label>
            <input v-if="field.field_type === 'text'" v-model="editAttrs[field.key]" class="inspector-input"
              :required="field.required" />
            <input v-else-if="field.field_type === 'number'" v-model.number="editAttrs[field.key]" type="number"
              class="inspector-input" :required="field.required" />
            <select v-else-if="field.field_type === 'select'" v-model="editAttrs[field.key]" class="inspector-input"
              :required="field.required">
              <option value="" disabled>Select {{ field.label }}</option>
              <option v-if="editAttrs[field.key] && !(field.options || []).includes(editAttrs[field.key])"
                :value="editAttrs[field.key]">
                {{ editAttrs[field.key] }} (legacy)
              </option>
              <option v-for="opt in field.options" :key="opt" :value="opt">{{ opt }}</option>
            </select>
          </div>

          <div class="inline-form-actions">
            <button type="submit" class="btn-save-inline" :disabled="savingInspector">
              {{ savingInspector ? 'Saving…' : 'Save Changes' }}
            </button>
            <button type="button" class="btn-refresh" @click="inspectorMode = 'view'">Cancel</button>
          </div>
        </form>

        <!-- ADD LINK FORM -->
        <form v-else-if="inspectorMode === 'add-link'" class="card-body" @submit.prevent="handleCreateLink">
          <div class="field">
            <label class="label">Direction</label>
            <select v-model="linkDirection" class="inspector-input">
              <option value="out">Outgoing (This → Target)</option>
              <option value="in">Incoming (Target → This)</option>
            </select>
          </div>

          <div class="field">
            <label class="label">Relation Type *</label>
            <select v-model="linkRelType" class="inspector-input" required>
              <option value="" disabled>-- Choose Relation --</option>
              <option v-for="r in relationTypes" :key="r.name" :value="r.name">
                {{ r.label }} ({{ r.name }})
              </option>
            </select>
          </div>

          <div class="field">
            <label class="label">Search Target Node *</label>
            <input v-model="linkTargetQuery" type="text" class="inspector-input" placeholder="Type node name…" />
            <div class="neighbor-list">
              <button v-for="cand in linkTargetCandidates" :key="cand.id" type="button" class="neighbor-item"
                :class="{ 'neighbor-selected': linkTargetId === cand.id }" @click="linkTargetId = cand.id">
                <span class="dot" :style="{ backgroundColor: cand.color }"></span>
                <span class="neighbor-name">{{ cand.label }}</span>
                <span class="neighbor-rel">{{ cand.typeLabel }}</span>
              </button>
            </div>
          </div>

          <div class="inline-form-actions">
            <button type="submit" class="btn-save-inline" :disabled="savingInspector || !linkTargetId || !linkRelType">
              {{ savingInspector ? 'Linking…' : 'Create Link' }}
            </button>
            <button type="button" class="btn-refresh" @click="inspectorMode = 'view'">Cancel</button>
          </div>
        </form>

        <!-- EDIT EDGE FORM -->
        <form v-else-if="inspectorMode === 'edit-edge'" class="card-body" @submit.prevent="handleSaveEdgeEdit">
          <div class="field">
            <label class="label">Relation Type *</label>
            <select v-model="editEdgeRel" class="inspector-input" required>
              <option v-for="r in relationTypes" :key="r.name" :value="r.name">
                {{ r.label }} ({{ r.name }})
              </option>
            </select>
          </div>

          <div class="field">
            <label class="label">Source (From)</label>
            <select v-model="editEdgeFrom" class="inspector-input" required>
              <option v-for="n in indexedNodes" :key="n.id" :value="n.id">{{ n.label }}</option>
            </select>
          </div>

          <div class="field">
            <label class="label">Target (To)</label>
            <select v-model="editEdgeTo" class="inspector-input" required>
              <option v-for="n in indexedNodes" :key="n.id" :value="n.id">{{ n.label }}</option>
            </select>
          </div>

          <button type="button" class="btn-refresh" @click="swapEditEdgeDirection">
            Swap Direction (From ↔ To)
          </button>

          <div class="inline-form-actions">
            <button type="submit" class="btn-save-inline" :disabled="savingInspector">
              {{ savingInspector ? 'Updating…' : 'Save Relationship' }}
            </button>
            <button type="button" class="btn-refresh" @click="inspectorMode = 'view'">Cancel</button>
          </div>
        </form>
      </aside>
    </transition>
  </div>
</template>

<style scoped>
.inspector-section {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
  border-top: 1px solid var(--border-color);
  padding-top: 0.6rem;
}

.section-label {
  font-size: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--text-secondary);
}

.attr-kv {
  display: flex;
  justify-content: space-between;
  gap: 0.5rem;
  font-size: 0.78rem;
}

.attr-k {
  color: var(--text-secondary);
}

.attr-v {
  color: var(--text-primary);
  font-weight: 500;
  text-align: right;
  word-break: break-word;
}

.neighbor-list {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  max-height: 150px;
  overflow-y: auto;
}

.neighbor-item {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  width: 100%;
  text-align: left;
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  border-radius: 5px;
  padding: 0.32rem 0.5rem;
  color: var(--text-primary);
  font-size: 0.76rem;
  cursor: pointer;
}

.neighbor-item:hover,
.neighbor-selected {
  border-color: var(--accent-color);
  color: var(--accent-color);
}

.neighbor-name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.neighbor-rel {
  font-size: 0.68rem;
  color: var(--text-secondary);
  flex-shrink: 0;
}

.inspector-input {
  width: 100%;
  background: var(--bg-input);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 5px;
  padding: 0.42rem 0.55rem;
  font-size: 0.82rem;
  box-sizing: border-box;
}

.inline-form-actions {
  display: flex;
  gap: 0.45rem;
  margin-top: 0.35rem;
}

.btn-save-inline {
  flex: 1;
  background: var(--accent-color);
  color: #fff;
  border: none;
  padding: 0.45rem 0.75rem;
  border-radius: 5px;
  font-weight: 600;
  font-size: 0.82rem;
  cursor: pointer;
}

.btn-save-inline:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.search-pill-wrap {
  position: relative;
}

.search-pill-input {
  width: 210px;
  padding: 0.42rem 0.85rem;
  background: rgba(26, 29, 36, 0.9);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  border: 1px solid var(--border-color);
  border-radius: 999px;
  color: var(--text-primary);
  font-size: 0.82rem;
  outline: none;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.16);
}

[data-theme="light"] .search-pill-input {
  background: rgba(255, 255, 255, 0.94);
}

.search-pill-input:focus {
  border-color: var(--accent-color);
}

.search-dropdown {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  width: 280px;
  max-height: 260px;
  overflow-y: auto;
  background: rgba(26, 29, 36, 0.96);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 0.35rem;
  box-shadow: 0 12px 28px rgba(0, 0, 0, 0.3);
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  z-index: 40;
}

[data-theme="light"] .search-dropdown {
  background: rgba(255, 255, 255, 0.98);
}

.search-result-item {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  width: 100%;
  text-align: left;
  background: transparent;
  border: none;
  border-radius: 6px;
  padding: 0.42rem 0.55rem;
  color: var(--text-primary);
  font-size: 0.8rem;
  cursor: pointer;
}

.search-result-item:hover {
  background: var(--bg-header);
}

.res-label {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.res-type {
  font-size: 0.7rem;
  color: var(--text-secondary);
}

.search-empty {
  padding: 0.5rem;
  font-size: 0.78rem;
  color: var(--text-secondary);
  text-align: center;
}

.popover-sublabel {
  font-size: 0.72rem;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--text-secondary);
}

.focus-actions {
  display: flex;
  gap: 0.4rem;
  flex-wrap: wrap;
  margin-bottom: 0.5rem;
}

.graph-workspace {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  border-radius: 8px;
  border: 1px solid var(--border-color);
  background: var(--bg-panel);
  box-sizing: border-box;
}

.cy-container {
  width: 100%;
  height: 100%;
  background: var(--bg-panel);
}

/* Floating top-left controls */
.floating-controls {
  position: absolute;
  top: 0.9rem;
  left: 0.9rem;
  z-index: 25;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.control-pills {
  display: flex;
  align-items: center;
  gap: 0.4rem;
}

.pill-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.42rem 0.78rem;
  background: rgba(26, 29, 36, 0.9);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  border: 1px solid var(--border-color);
  border-radius: 999px;
  color: var(--text-primary);
  font-size: 0.82rem;
  font-weight: 500;
  cursor: pointer;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.16);
}

[data-theme="light"] .pill-btn {
  background: rgba(255, 255, 255, 0.92);
}

.pill-btn:hover,
.pill-btn.active {
  border-color: var(--accent-color);
  color: var(--accent-color);
}

.save-pill {
  border-color: var(--accent-color);
  color: var(--accent-color);
  font-weight: 600;
}

.controls-popover {
  width: 280px;
  background: rgba(26, 29, 36, 0.92);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid var(--border-color);
  border-radius: 10px;
  padding: 0.85rem;
  display: flex;
  flex-direction: column;
  gap: 0.65rem;
  box-shadow: 0 12px 28px rgba(0, 0, 0, 0.28);
}

[data-theme="light"] .controls-popover {
  background: rgba(255, 255, 255, 0.95);
}

.popover-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.6rem;
  font-size: 0.82rem;
  color: var(--text-secondary);
}

.popover-row select {
  width: 145px;
  flex-shrink: 0;
  background: var(--bg-input);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  padding: 0.3rem 0.45rem;
  font-size: 0.8rem;
}

.popover-actions {
  display: flex;
  gap: 0.4rem;
  flex-wrap: wrap;
}

.popover-divider {
  height: 1px;
  background: var(--border-color);
}

.btn-refresh {
  background: var(--bg-header);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  padding: 0.32rem 0.6rem;
  border-radius: 5px;
  cursor: pointer;
  font-size: 0.78rem;
}

.btn-refresh:hover:not(:disabled) {
  background: var(--accent-color);
  color: #fff;
}

.legend {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
}

.legend-item {
  display: flex;
  align-items: center;
  gap: 0.32rem;
  background: transparent;
  border: 1px solid var(--border-color);
  border-radius: 999px;
  padding: 0.18rem 0.55rem;
  font-size: 0.74rem;
  color: var(--text-secondary);
  cursor: pointer;
}

.legend-item.legend-hidden {
  opacity: 0.4;
  text-decoration: line-through;
}

.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.canvas-controls {
  position: absolute;
  bottom: 1rem;
  left: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
  z-index: 15;
}

.canvas-controls button {
  min-width: 36px;
  height: 32px;
  padding: 0 0.5rem;
  background: rgba(26, 29, 36, 0.9);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  cursor: pointer;
  font-weight: 600;
  font-size: 0.85rem;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
}

[data-theme="light"] .canvas-controls button {
  background: rgba(255, 255, 255, 0.92);
}

.canvas-controls button:hover {
  background: var(--accent-color);
  color: #fff;
}

.inspector-card {
  position: absolute;
  top: 0.9rem;
  right: 0.9rem;
  width: 300px;
  max-height: calc(100% - 1.8rem);
  background: rgba(26, 29, 36, 0.9);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
  z-index: 20;
  box-shadow: 0 10px 25px -5px rgba(0, 0, 0, 0.35);
  overflow-y: auto;
}

[data-theme="light"] .inspector-card {
  background: rgba(255, 255, 255, 0.94);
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
}

.btn-delete:hover {
  background: #c53030;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.18s ease, transform 0.18s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
</style>