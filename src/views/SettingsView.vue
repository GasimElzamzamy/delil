<script setup lang="ts">

import { ref, computed, onMounted } from 'vue';
import { useTheme, type ThemeMode } from '../composables/useTheme';
import { useDb, type FieldConfig, type EntityTypeSchema } from '../composables/useDb';
import Icon from '../components/Icon.vue';
import { useGraphSettings } from '../composables/useGraphSettings';

const { graphSettings, resetGraphSettings } = useGraphSettings();


const { theme, setTheme } = useTheme();
const {
  entityTypes,
  loadEntityTypes,
  saveEntityType,
  deleteEntityType,
  relationTypes,
  loadRelationTypes,
  saveRelationType,
  deleteRelationType,
  formatFromTemplate,
  clearGraphPositions,
} = useDb();
const activeSubTab = ref<'appearance' | 'schemas' | 'relations' | 'graph'>('appearance');
const viewMode = ref<'list' | 'form'>('list');
const relViewMode = ref<'list' | 'form'>('list');
const editingRelId = ref<string | null>(null);
const relName = ref('');
const relLabel = ref('');
const relAllowedFrom = ref<string[]>([]);
const relAllowedTo = ref<string[]>([]);

// Form state
const editingTypeId = ref<string | null>(null);
const typeName = ref('');
const typeLabel = ref('');
const nodeShape = ref('ellipse');
const nodeColor = ref('#3182ce');
const nodeIcon = ref('building');
const customFields = ref<FieldConfig[]>([]);

// Field builder temporary state
const fieldKey = ref('');
const fieldLabel = ref('');
const fieldType = ref<'text' | 'number' | 'select'>('text');
const fieldRequired = ref(false);
const fieldOptionsRaw = ref('');


const labelTemplate = ref('');

function insertTokenToTemplate(key: string) {
  const token = `{${key}}`;
  labelTemplate.value = labelTemplate.value
    ? `${labelTemplate.value.trim()} ${token}`
    : token;
}

const liveTemplatePreview = computed(() => {
  const sampleAttrs: Record<string, string> = {};
  for (const f of customFields.value) {
    sampleAttrs[f.key] = f.options?.length ? f.options[0] : `<${f.label}>`;
  }
  const tempSchema = { name: typeName.value, label: typeLabel.value, fields: customFields.value };
  return formatFromTemplate(tempSchema, sampleAttrs, typeLabel.value || 'Entity', labelTemplate.value);
});

const unknownTemplateTokens = computed(() => {
  if (!labelTemplate.value) return [];
  const normalize = (s: string) => s.trim().toLowerCase().replace(/[\s-]+/g, '_');
  const valid = new Set<string>();
  for (const f of customFields.value) {
    valid.add(normalize(f.key));
    valid.add(normalize(f.label));
  }
  const matches = [...labelTemplate.value.matchAll(/\{([^}]+)\}/g)].map((m) => m[1].trim());
  return matches.filter((tok) => !valid.has(normalize(tok)));
});

// Interactive Option Chip Builder State
const optionInput = ref('');
const stagedOptions = ref<string[]>([]);

const editingFieldIndex = ref<number | null>(null);

function addOptionChip() {
  const val = optionInput.value.trim();
  if (val && !stagedOptions.value.includes(val)) {
    stagedOptions.value.push(val);
    optionInput.value = '';
  }
}

function removeOptionChip(index: number) {
  stagedOptions.value.splice(index, 1);
}

function resetFieldBuilder() {
  editingFieldIndex.value = null;
  fieldKey.value = '';
  fieldLabel.value = '';
  fieldType.value = 'text';
  fieldRequired.value = false;
  stagedOptions.value = [];
  optionInput.value = '';
}

function openCreateForm() {
  editingTypeId.value = null;
  typeName.value = '';
  typeLabel.value = '';
  labelTemplate.value = '';
  nodeShape.value = 'ellipse';
  nodeColor.value = '#3182ce';
  nodeIcon.value = 'building';
  customFields.value = [];
  resetFieldBuilder();
  viewMode.value = 'form';
}

function openEditForm(schema: EntityTypeSchema) {
  editingTypeId.value = schema.id || null;
  typeName.value = schema.name;
  typeLabel.value = schema.label;
  labelTemplate.value = schema.label_template || '';
  nodeShape.value = schema.shape || 'ellipse';
  nodeColor.value = schema.color || '#3182ce';
  nodeIcon.value = schema.icon || 'building';
  // Deep copy so canceling never mutates the live store
  customFields.value = schema.fields.map((f) => ({
    ...f,
    options: f.options ? [...f.options] : undefined,
  }));
  resetFieldBuilder();
  viewMode.value = 'form';
}

function startEditField(index: number) {
  const f = customFields.value[index];
  editingFieldIndex.value = index;
  fieldKey.value = f.key;
  fieldLabel.value = f.label;
  fieldType.value = f.field_type;
  fieldRequired.value = f.required;
  stagedOptions.value = f.options ? [...f.options] : [];
  optionInput.value = '';
}

function addFieldToSchema() {
  if (!fieldKey.value.trim() || !fieldLabel.value.trim()) return;

  const isEditing = editingFieldIndex.value !== null;
  const key = isEditing
    ? customFields.value[editingFieldIndex.value!].key // Lock existing key
    : fieldKey.value.trim().toLowerCase().replace(/\s+/g, '_');

  const options = fieldType.value === 'select' ? [...stagedOptions.value] : undefined;

  const updatedField: FieldConfig = {
    key,
    label: fieldLabel.value.trim(),
    field_type: fieldType.value,
    required: fieldRequired.value,
    options,
  };

  if (isEditing) {
    customFields.value[editingFieldIndex.value!] = updatedField;
  } else {
    if (customFields.value.some((f) => f.key === key)) {
      alert(`A field with key "${key}" already exists.`);
      return;
    }
    customFields.value.push(updatedField);
  }

  resetFieldBuilder();
}

function removeField(index: number) {
  if (editingFieldIndex.value === index) {
    resetFieldBuilder();
  } else if (editingFieldIndex.value !== null && index < editingFieldIndex.value) {
    editingFieldIndex.value -= 1;
  }
  customFields.value.splice(index, 1);
}

async function handleClearPositions() {
  if (!confirm('Clear all saved node positions from the database? The next graph load will auto-arrange nodes.')) {
    return;
  }
  try {
    await clearGraphPositions();
    alert('Saved graph positions cleared.');
  } catch (err) {
    alert(`Failed to clear positions: ${err}`);
  }
}

async function handleSaveType() {
  if (!typeName.value || !typeLabel.value) return;
  try {
    await saveEntityType(
      editingTypeId.value,
      typeName.value.trim(),
      typeLabel.value.trim(),
      nodeShape.value,
      nodeColor.value,
      nodeIcon.value,
      labelTemplate.value,
      customFields.value
    );
    viewMode.value = 'list';
  } catch (err) {
    alert(`Failed to save Entity Type: ${err}`);
  }
}

async function handleDeleteType(id: string) {
  if (confirm(`Delete this Entity Type schema?`)) {
    await deleteEntityType(id);
  }
}

function openCreateRelForm() {
  editingRelId.value = null;
  relName.value = '';
  relLabel.value = '';
  relAllowedFrom.value = [];
  relAllowedTo.value = [];
  relViewMode.value = 'form';
}

function openEditRelForm(schema: any) {
  editingRelId.value = schema.id || null;
  relName.value = schema.name;
  relLabel.value = schema.label;
  relAllowedFrom.value = [...(schema.allowed_from || [])];
  relAllowedTo.value = [...(schema.allowed_to || [])];
  relViewMode.value = 'form';
}

async function handleSaveRelType() {
  if (!relName.value || !relLabel.value) return;
  try {
    await saveRelationType(
      editingRelId.value,
      relName.value.trim(),
      relLabel.value.trim(),
      relAllowedFrom.value,
      relAllowedTo.value
    );
    relViewMode.value = 'list';
  } catch (err) {
    alert(`Failed to save Relation Type: ${err}`);
  }
}

async function handleDeleteRelType(id: string) {
  if (confirm(`Delete this Relation Type schema?`)) {
    await deleteRelationType(id);
  }
}

onMounted(() => {
  loadEntityTypes();
  loadRelationTypes();
});
</script>

<template>
  <div class="settings-workspace">
    <nav class="settings-nav">
      <button :class="{ active: activeSubTab === 'appearance' }" @click="activeSubTab = 'appearance'">
        <Icon name="sun" size="16" /> Appearance
      </button>
      <button :class="{ active: activeSubTab === 'graph' }" @click="activeSubTab = 'graph'">
        <Icon name="map" size="16" /> Graph & Network
      </button>
      <button :class="{ active: activeSubTab === 'schemas' }" @click="activeSubTab = 'schemas'">
        <Icon name="entities" size="16" /> Entity Types Management
      </button>
      <button :class="{ active: activeSubTab === 'relations' }" @click="activeSubTab = 'relations'">
        <Icon name="relationships" size="16" /> Relation Types
      </button>
    </nav>

    <!-- APPEARANCE TAB -->
    <div v-if="activeSubTab === 'appearance'" class="section-card">
      <div class="section-header">
        <Icon name="sun" size="20" />
        <div>
          <h3>Appearance</h3>
          <p>Customize application interface styling and color scheme.</p>
        </div>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-title">Theme Mode</span>
          <span class="setting-description">Select preferred theme or match operating system preference.</span>
        </div>

        <div class="segmented-control">
          <button v-for="opt in [
            { mode: 'system', label: 'System', icon: 'monitor' },
            { mode: 'dark', label: 'Dark', icon: 'moon' },
            { mode: 'light', label: 'Light', icon: 'sun' }
          ]" :key="opt.mode" :class="['segment-btn', { active: theme === opt.mode }]"
            @click="setTheme(opt.mode as ThemeMode)">
            <Icon :name="opt.icon" size="16" />
            <span>{{ opt.label }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- ENTITY TYPE SCHEMA MANAGEMENT TAB -->
    <div v-if="activeSubTab === 'schemas'" class="section-card">
      <div class="section-header-action">
        <div>
          <h3>Entity Types Schema</h3>
          <p>Manage node classifications, graph styling, and mandatory fields.</p>
        </div>
        <button v-if="viewMode === 'list'" class="btn-primary" @click="openCreateForm">+ Create Entity Type</button>
        <button v-else class="btn-secondary" @click="viewMode = 'list'">Back to List</button>
      </div>

      <!-- VIEW MODE 1: ENTITY TYPE LIST GRID -->
      <div v-if="viewMode === 'list'" class="schema-grid">
        <div v-for="t in entityTypes" :key="t.id" class="schema-card">
          <div class="card-top">
            <div class="type-badge" :style="{ backgroundColor: t.color || '#3182ce' }">
              <span class="shape-indicator">{{ (t.shape || 'ellipse').toUpperCase() }}</span>
            </div>
            <div>
              <h4 class="type-name">{{ t.label }}</h4>
              <code class="type-identifier">{{ t.name }}</code>
            </div>
          </div>

          <div class="fields-preview">
            <span class="fields-count">{{ t.fields.length }} Schema Fields:</span>
            <div class="tags-wrapper">
              <span v-for="f in t.fields" :key="f.key" :class="['field-tag', { required: f.required }]">
                {{ f.label }}{{ f.required ? ' *' : '' }}
              </span>
            </div>
          </div>

          <div class="card-actions">
            <button class="btn-secondary-sm" @click="openEditForm(t)">Edit</button>
            <button class="btn-danger-sm" @click="handleDeleteType(t.id!)">Delete</button>
          </div>
        </div>
      </div>

      <!-- VIEW MODE 2: CREATE / EDIT FORM -->
      <form v-else @submit.prevent="handleSaveType" class="add-type-form">
        <h4>{{ editingTypeId ? 'Edit Entity Type' : 'Define New Entity Category' }}</h4>

        <div class="form-row">
          <div>
            <label>Type Identifier *</label>
            <input v-model="typeName" placeholder="Identifier (e.g. university)" required :disabled="!!editingTypeId" />
          </div>
          <div>
            <label>Display Label *</label>
            <input v-model="typeLabel" placeholder="Label (e.g. University)" required />
          </div>
        </div>

        <!-- Node Visual Appearance Configuration -->
        <div class="visual-config-box">
          <h5>Graph Node Styling</h5>
          <div class="visual-inputs">
            <div>
              <label>Node Shape</label>
              <select v-model="nodeShape">
                <option value="ellipse">Ellipse (Circle)</option>
                <option value="rectangle">Rectangle (Square)</option>
                <option value="diamond">Diamond</option>
                <option value="hexagon">Hexagon</option>
                <option value="triangle">Triangle</option>
              </select>
            </div>

            <div>
              <label>Node Color</label>
              <div class="color-picker-row">
                <input type="color" v-model="nodeColor" class="color-swatch" />
                <input type="text" v-model="nodeColor" class="color-text" />
              </div>
            </div>
          </div>
        </div>

        <!-- Custom Field Builder -->
        <div class="field-builder">
          <h5>{{ editingFieldIndex !== null ? 'Edit Field' : 'Custom Metadata Fields' }}</h5>
          <div class="builder-inputs">
            <input v-model="fieldLabel" placeholder="Field Label (e.g. Sector)" />
            <input v-model="fieldKey" placeholder="Field Key (e.g. sector)" :disabled="editingFieldIndex !== null"
              :title="editingFieldIndex !== null ? 'Field key is locked to protect existing entity data' : ''" />
            <select v-model="fieldType">
              <option value="text">Text Input</option>
              <option value="number">Number Input</option>
              <option value="select">Dropdown Select</option>
            </select>
            <label class="checkbox-label">
              <input type="checkbox" v-model="fieldRequired" /> Required
            </label>
            <div style="display: flex; gap: 0.35rem;">
              <button type="button" class="btn-secondary" @click="addFieldToSchema">
                {{ editingFieldIndex !== null ? 'Update Field' : '+ Add Field' }}
              </button>
              <button v-if="editingFieldIndex !== null" type="button" class="btn-secondary-sm"
                @click="resetFieldBuilder">
                Cancel
              </button>
            </div>
          </div>

          <p v-if="editingFieldIndex !== null" class="edit-lock-note">
            Field <code>key</code> is locked to preserve existing entity attributes. Removing options or tightening
            <em>Required</em> won't delete existing data.
          </p>

          <!-- Interactive Dropdown Option Builder -->
          <div v-if="fieldType === 'select'" class="options-builder">
            <label class="sub-label">Configure Dropdown Select Options:</label>
            <div class="options-input-row">
              <input v-model="optionInput" placeholder="Type option value and click + Option or press Enter"
                @keydown.enter.prevent="addOptionChip" />
              <button type="button" class="btn-secondary-sm" @click="addOptionChip">+ Option</button>
            </div>

            <div v-if="stagedOptions.length > 0" class="options-chips">
              <span v-for="(opt, idx) in stagedOptions" :key="idx" class="chip">
                {{ opt }}
                <span class="chip-remove" @click="removeOptionChip(idx)">×</span>
              </span>
            </div>
          </div>

          <!-- Staged Schema Fields -->
          <ul v-if="customFields.length > 0" class="staged-fields">
            <li v-for="(f, idx) in customFields" :key="f.key"
              :class="{ 'is-editing-field': editingFieldIndex === idx }">
              <div>
                <strong>{{ f.label }}</strong> (<code>{{ f.key }}</code>) - {{ f.field_type }} [{{ f.required ?
                  'Required' : 'Optional' }}]
                <div v-if="f.options && f.options.length > 0" class="field-options-preview">
                  Options: {{ f.options.join(', ') }}
                </div>
              </div>
              <div class="staged-field-actions">
                <button type="button" class="btn-secondary-sm" @click="startEditField(idx)">Edit</button>
                <button type="button" class="remove-btn" @click="removeField(idx)">×</button>
              </div>
            </li>
          </ul>
        </div>

        <!-- Display Name Format Builder -->
        <div class="visual-config-box">
          <h5>Display Name Format</h5>
          <label>Combine custom fields using <code>{field_key}</code> placeholders (empty optional fields
            auto-clean):</label>
          <input v-model="labelTemplate"
            placeholder="e.g. {first_name} {last_name}  or  {category} - {name} ({size})" />

          <div v-if="customFields.length > 0" class="pill-inserter">
            <span class="sub-label" style="margin: 0;">Insert field:</span>
            <button v-for="f in customFields" :key="f.key" type="button" class="token-pill"
              @click="insertTokenToTemplate(f.key)">
              + {{ '{' + f.key + '}' }}
            </button>
          </div>

          <div class="preview-banner">
            <span class="sub-label" style="margin: 0;">Live Preview:</span>
            <strong>{{ liveTemplatePreview }}</strong>
          </div>

          <div v-if="unknownTemplateTokens.length > 0" class="token-warning">
            Unknown field placeholder(s): <code>{{ unknownTemplateTokens.map(t => '{' + t + '}').join(', ') }}</code> —
            click
            a field pill above to insert valid keys.
          </div>
        </div>

        <div class="form-actions">
          <button type="submit" class="btn-primary">Save Entity Type Schema</button>
          <button type="button" class="btn-secondary" @click="viewMode = 'list'">Cancel</button>
        </div>
      </form>
    </div>

    <!-- RELATION TYPES SCHEMA MANAGEMENT TAB -->
    <div v-if="activeSubTab === 'relations'" class="section-card">
      <div class="section-header-action">
        <div>
          <h3>Relation Types & Restrictions</h3>
          <p>Define edge labels and restrict valid source and target entity types.</p>
        </div>
        <button v-if="relViewMode === 'list'" class="btn-primary" @click="openCreateRelForm">+ Create Relation
          Type</button>
        <button v-else class="btn-secondary" @click="relViewMode = 'list'">Back to List</button>
      </div>

      <!-- LIST VIEW -->
      <div v-if="relViewMode === 'list'" class="schema-grid">
        <div v-for="r in relationTypes" :key="r.id" class="schema-card">
          <div class="card-top">
            <div>
              <h4 class="type-name">{{ r.label }}</h4>
              <code class="type-identifier">{{ r.name }}</code>
            </div>
          </div>

          <div class="fields-preview">
            <span class="fields-count">From (Source):</span>
            <div class="tags-wrapper">
              <span v-if="!r.allowed_from?.length" class="field-tag">Any Entity Type</span>
              <span v-for="t in r.allowed_from" :key="t" class="field-tag required">{{ t }}</span>
            </div>

            <span class="fields-count" style="margin-top: 0.35rem;">To (Target):</span>
            <div class="tags-wrapper">
              <span v-if="!r.allowed_to?.length" class="field-tag">Any Entity Type</span>
              <span v-for="t in r.allowed_to" :key="t" class="field-tag required">{{ t }}</span>
            </div>
          </div>

          <div class="card-actions">
            <button class="btn-secondary-sm" @click="openEditRelForm(r)">Edit</button>
            <button class="btn-danger-sm" @click="handleDeleteRelType(r.id!)">Delete</button>
          </div>
        </div>
      </div>

      <!-- CREATE / EDIT FORM -->
      <form v-else @submit.prevent="handleSaveRelType" class="add-type-form">
        <h4>{{ editingRelId ? 'Edit Relation Type' : 'Define New Relation Type' }}</h4>

        <div class="form-row">
          <div>
            <label>Relation Identifier *</label>
            <input v-model="relName" placeholder="e.g. SUPPLIES_TO" required :disabled="!!editingRelId" />
          </div>
          <div>
            <label>Display Label *</label>
            <input v-model="relLabel" placeholder="e.g. Supplies To" required />
          </div>
        </div>

        <div class="visual-config-box">
          <h5>Endpoint Restrictions (Leave unchecked to allow all types)</h5>
          <div class="visual-inputs">
            <div>
              <label>Allowed Source Types (From)</label>
              <div class="tags-wrapper" style="flex-direction: column; gap: 0.4rem;">
                <label v-for="et in entityTypes" :key="et.name" class="checkbox-label">
                  <input type="checkbox" :value="et.name" v-model="relAllowedFrom" />
                  {{ et.label }} (<code>{{ et.name }}</code>)
                </label>
              </div>
            </div>

            <div>
              <label>Allowed Target Types (To)</label>
              <div class="tags-wrapper" style="flex-direction: column; gap: 0.4rem;">
                <label v-for="et in entityTypes" :key="et.name" class="checkbox-label">
                  <input type="checkbox" :value="et.name" v-model="relAllowedTo" />
                  {{ et.label }} (<code>{{ et.name }}</code>)
                </label>
              </div>
            </div>
          </div>
        </div>

        <div class="form-actions">
          <button type="submit" class="btn-primary">Save Relation Type</button>
          <button type="button" class="btn-secondary" @click="relViewMode = 'list'">Cancel</button>
        </div>
      </form>
    </div>

    <!-- GRAPH & NETWORK DEFAULTS TAB -->
    <div v-if="activeSubTab === 'graph'" class="section-card">
      <div class="section-header">
        <Icon name="map" size="20" />
        <div>
          <h3>Graph & Network Defaults</h3>
          <p>Configure default layout behavior. You can still toggle labels and zoom live inside the Graph view.</p>
        </div>
      </div>

      <div class="add-type-form">
        <div class="form-row">
          <div>
            <label>Default Layout Algorithm</label>
            <select v-model="graphSettings.defaultLayout">
              <option value="cose">Force Directed (COSE)</option>
              <option value="concentric">Concentric</option>
              <option value="grid">Grid</option>
            </select>
          </div>
          <div>
            <label>Layout Spacing</label>
            <select v-model="graphSettings.layoutSpacing">
              <option value="compact">Compact</option>
              <option value="balanced">Balanced (Recommended)</option>
              <option value="spread">Spread Out</option>
            </select>
          </div>
        </div>

        <div class="form-row">
          <div>
            <label>Default Node Labels</label>
            <select v-model="graphSettings.defaultNodeLabelMode">
              <option value="compact">Compact (truncated)</option>
              <option value="full">Full Schema Name</option>
              <option value="hover">Show on Hover / Select</option>
            </select>
          </div>
          <div>
            <label>Default Edge Labels</label>
            <select v-model="graphSettings.defaultEdgeLabelMode">
              <option value="hover">Show on Hover / Select</option>
              <option value="always">Always Visible</option>
              <option value="hidden">Hidden</option>
            </select>
          </div>
        </div>

        <div class="visual-config-box">
          <label class="checkbox-label">
            <input type="checkbox" v-model="graphSettings.autoSavePositions" />
            Auto-save node positions to database when dragged (included in <code>.surql</code> backups)
          </label>
          <label class="checkbox-label">
            <input type="checkbox" v-model="graphSettings.scaleByDegree" />
            Scale node size slightly by number of connections (highlights hubs)
          </label>
        </div>

        <div class="form-actions">
          <button type="button" class="btn-secondary" @click="resetGraphSettings">Reset Defaults</button>
          <button type="button" class="btn-danger-sm" style="padding: 0.65rem 1rem;" @click="handleClearPositions">
            Clear Saved Node Positions
          </button>
        </div>
      </div>
    </div>

  </div>
</template>

<style scoped>
/* Main Layout & Workspace */
.settings-workspace {
  width: 100%;
  max-width: 900px;
  height: 100%;
  overflow-y: auto;
  padding-right: 0.4rem;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.settings-workspace::-webkit-scrollbar {
  width: 6px;
}

.settings-workspace::-webkit-scrollbar-track {
  background: transparent;
}

.settings-workspace::-webkit-scrollbar-thumb {
  background: var(--border-color);
  border-radius: 3px;
}

.settings-workspace::-webkit-scrollbar-thumb:hover {
  background: var(--text-secondary);
}

.settings-nav {
  display: flex;
  gap: 0.5rem;
  border-bottom: 1px solid var(--border-color);
  padding-bottom: 0.5rem;
}

.settings-nav button {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 1rem;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--text-secondary);
  cursor: pointer;
  font-size: 0.9rem;
  transition: all 0.15s ease;
}

.settings-nav button:hover {
  color: var(--text-primary);
  background: var(--bg-header);
}

.settings-nav button.active {
  background: var(--bg-panel);
  color: var(--accent-color);
  font-weight: 600;
}

/* Cards & Headers */
.section-card {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1.5rem;
}

.section-header {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
  margin-bottom: 1.25rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid var(--border-color);
}

.section-header-action {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 1.25rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid var(--border-color);
}

.section-header-action h3,
.section-header h3 {
  margin: 0;
  font-size: 1.1rem;
  color: var(--text-primary);
}

.section-header-action p,
.section-header p {
  margin: 0.2rem 0 0;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

/* Appearance Controls */
.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.5rem;
  flex-wrap: wrap;
}

.setting-info {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}

.setting-title {
  font-weight: 600;
  font-size: 0.95rem;
  color: var(--text-primary);
}

.setting-description {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.segmented-control {
  display: inline-flex;
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 4px;
  gap: 4px;
}

.segment-btn {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 1rem;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 0.85rem;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease-in-out;
}

.segment-btn:hover {
  color: var(--text-primary);
}

.segment-btn.active {
  background: var(--bg-panel);
  color: var(--accent-color);
  font-weight: 600;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

/* Entity Types Grid Management */
.schema-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 1rem;
}

.schema-card {
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
  justify-content: space-between;
}

.card-top {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.type-badge {
  width: 42px;
  height: 42px;
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #fff;
}

.shape-indicator {
  font-size: 0.65rem;
  font-weight: 800;
  letter-spacing: 0.05em;
}

.type-name {
  margin: 0;
  font-size: 1rem;
  color: var(--text-primary);
}

.type-identifier {
  font-size: 0.75rem;
  background: var(--code-bg);
  color: var(--code-text);
  padding: 0.1rem 0.35rem;
  border-radius: 4px;
}

.fields-preview {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.fields-count {
  font-size: 0.75rem;
  color: var(--text-secondary);
}

.tags-wrapper {
  display: flex;
  gap: 0.35rem;
  flex-wrap: wrap;
}

.field-tag {
  background: var(--bg-header);
  color: var(--text-secondary);
  font-size: 0.75rem;
  padding: 0.15rem 0.5rem;
  border-radius: 4px;
  border: 1px solid var(--border-color);
}

.field-tag.required {
  border-color: var(--accent-color);
  color: var(--accent-color);
  font-weight: 600;
}

.card-actions {
  display: flex;
  gap: 0.5rem;
  border-top: 1px solid var(--border-color);
  padding-top: 0.65rem;
}

/* Form inputs & Builder Styling */
.add-type-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.add-type-form h4 {
  margin: 0;
  font-size: 1rem;
  color: var(--text-primary);
}

.form-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1rem;
}

.form-row label,
.visual-inputs label,
.dynamic-field label {
  display: block;
  font-size: 0.85rem;
  color: var(--text-secondary);
  margin-bottom: 0.3rem;
}

.form-row input,
.builder-inputs input,
.builder-inputs select,
.visual-inputs select,
.options-input {
  width: 100%;
  background-color: var(--bg-input);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  padding: 0.65rem 0.85rem;
  font-size: 0.9rem;
  box-sizing: border-box;
}

.form-row input:focus,
.builder-inputs input:focus,
.builder-inputs select:focus,
.visual-inputs select:focus,
.options-input:focus {
  outline: none;
  border-color: var(--accent-color);
}

.visual-config-box {
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.visual-config-box h5,
.field-builder h5 {
  margin: 0;
  font-size: 0.85rem;
  color: var(--text-secondary);
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.visual-inputs {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1rem;
}

.color-picker-row {
  display: flex;
  gap: 0.5rem;
  align-items: center;
}

.color-swatch {
  width: 40px;
  height: 38px;
  padding: 2px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-input);
  cursor: pointer;
}

.color-text {
  flex: 1;
}

.field-builder {
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  padding: 1rem;
  border-radius: 6px;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.builder-inputs {
  display: grid;
  grid-template-columns: 1.5fr 1.5fr 1.2fr auto auto;
  gap: 0.5rem;
  align-items: center;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.85rem;
  color: var(--text-primary);
  cursor: pointer;
  white-space: nowrap;
}

.staged-fields {
  list-style: none;
  padding: 0;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.staged-fields li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  padding: 0.4rem 0.75rem;
  border-radius: 4px;
  font-size: 0.85rem;
}

.remove-btn {
  background: transparent;
  border: none;
  color: #e53e3e;
  font-weight: 700;
  font-size: 1.1rem;
  cursor: pointer;
}

.form-actions {
  display: flex;
  gap: 0.75rem;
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

.pill-inserter {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  flex-wrap: wrap;
}

.token-pill {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  color: var(--accent-color);
  font-family: monospace;
  font-size: 0.78rem;
  padding: 0.2rem 0.55rem;
  border-radius: 4px;
  cursor: pointer;
}

.token-pill:hover {
  border-color: var(--accent-color);
  background: var(--bg-header);
}

.preview-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--bg-panel);
  border: 1px dashed var(--border-color);
  padding: 0.5rem 0.75rem;
  border-radius: 5px;
  font-size: 0.85rem;
}

.token-warning {
  color: #e53e3e;
  font-size: 0.8rem;
}

.staged-field-actions {
  display: flex;
  align-items: center;
  gap: 0.45rem;
}

.staged-fields li.is-editing-field {
  border-color: var(--accent-color);
}

.edit-lock-note {
  margin: 0;
  font-size: 0.78rem;
  color: var(--text-secondary);
}

.builder-inputs input:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}
</style>