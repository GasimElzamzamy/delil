<script setup lang="ts">
import { ref } from 'vue';
import { useTheme, type ThemeMode } from '../composables/useTheme';
import { useSchemaRegistry } from '../composables/useSchemaRegistry';
import Icon from '../components/Icon.vue';

const { theme, setTheme } = useTheme();
const { categories, relationshipRules, addCategorySchema, addRelationshipRule } = useSchemaRegistry();
const activeSubTab = ref<'appearance' | 'schemas' | 'edges'>('appearance');

// New Category Form State
const newCatId = ref('');
const newCatLabel = ref('');

// New Relationship Edge Form State
const newRuleId = ref('');
const newRuleLabel = ref('');
const selectedSources = ref<string[]>([]);
const selectedTargets = ref<string[]>([]);

function handleCreateCategory() {
  if (!newCatId.value || !newCatLabel.value) return;
  addCategorySchema({
    id: newCatId.value.trim(),
    label: newCatLabel.value.trim(),
    fields: [],
  });
  newCatId.value = '';
  newCatLabel.value = '';
}

function handleCreateRule() {
  if (!newRuleId.value || !selectedSources.value.length || !selectedTargets.value.length) return;
  addRelationshipRule({
    id: newRuleId.value.trim().toUpperCase(),
    label: newRuleLabel.value || newRuleId.value,
    allowedSources: [...selectedSources.value],
    allowedTargets: [...selectedTargets.value],
    description: 'Custom user defined edge constraint',
  });
  newRuleId.value = '';
  newRuleLabel.value = '';
  selectedSources.value = [];
  selectedTargets.value = [];
}

const options: { mode: ThemeMode; label: string; icon: string }[] = [
  { mode: 'system', label: 'System', icon: 'monitor' },
  { mode: 'dark', label: 'Dark', icon: 'moon' },
  { mode: 'light', label: 'Light', icon: 'sun' },
];
</script>

<template>
  <div class="settings-workspace">
    <nav class="settings-nav">
      <button :class="{ active: activeSubTab === 'appearance' }" @click="activeSubTab = 'appearance'">
        <Icon name="sun" size="16" /> Appearance
      </button>
      <button :class="{ active: activeSubTab === 'schemas' }" @click="activeSubTab = 'schemas'">
        <Icon name="entities" size="16" /> Entity Types
      </button>
      <button :class="{ active: activeSubTab === 'edges' }" @click="activeSubTab = 'edges'">
        <Icon name="relationships" size="16" /> Relationship Rules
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
          <button
            v-for="opt in [
              { mode: 'system', label: 'System', icon: 'monitor' },
              { mode: 'dark', label: 'Dark', icon: 'moon' },
              { mode: 'light', label: 'Light', icon: 'sun' }
            ]"
            :key="opt.mode"
            :class="['segment-btn', { active: theme === opt.mode }]"
            @click="setTheme(opt.mode as ThemeMode)"
          >
            <Icon :name="opt.icon" size="16" />
            <span>{{ opt.label }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- ENTITY SCHEMAS TAB -->
    <div v-if="activeSubTab === 'schemas'" class="section-card">
      <div class="section-header">
        <Icon name="entities" size="20" />
        <div>
          <h3>Entity Category Schemas</h3>
          <p>Manage organizational entity categories and mandatory metadata rules.</p>
        </div>
      </div>

      <div class="schema-list">
        <div v-for="cat in categories" :key="cat.id" class="schema-item">
          <div>
            <strong>{{ cat.label }}</strong> <code>{{ cat.id }}</code>
            <div class="fields-tags">
              <span v-for="f in cat.fields" :key="f.key" class="field-tag">
                {{ f.label }} {{ f.required ? '*' : '' }}
              </span>
            </div>
          </div>
        </div>
      </div>

      <form @submit.prevent="handleCreateCategory" class="add-form">
        <h4>Register New Entity Type</h4>
        <div class="form-row">
          <input v-model="newCatId" placeholder="Type ID (e.g. ResearchLab)" required />
          <input v-model="newCatLabel" placeholder="Display Label (e.g. Research Lab)" required />
          <button type="submit" class="btn-primary">Add Type</button>
        </div>
      </form>
    </div>

    <!-- RELATIONSHIP EDGE RULES TAB -->
    <div v-if="activeSubTab === 'edges'" class="section-card">
      <div class="section-header">
        <Icon name="relationships" size="20" />
        <div>
          <h3>Graph Edge Constraints</h3>
          <p>Define which node types can legally connect through specific relationships.</p>
        </div>
      </div>

      <div class="schema-list">
        <div v-for="rule in relationshipRules" :key="rule.id" class="schema-item">
          <div>
            <strong>{{ rule.label }}</strong>
            <p class="rule-desc">
              Allowed: <code>[{{ rule.allowedSources.join(', ') }}]</code> ➔ <code>[{{ rule.allowedTargets.join(', ') }}]</code>
            </p>
          </div>
        </div>
      </div>

      <form @submit.prevent="handleCreateRule" class="add-form">
        <h4>Register New Relationship Edge Rule</h4>
        <div class="form-column">
          <input v-model="newRuleId" placeholder="Edge ID (e.g. INVESTED_IN)" required />
          <input v-model="newRuleLabel" placeholder="Display Label" />
          
          <div class="selectors-row">
            <div>
              <label>Valid Source Node Types:</label>
              <select v-model="selectedSources" multiple class="multi-select">
                <option value="Person">Person</option>
                <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.label }}</option>
              </select>
            </div>
            <div>
              <label>Valid Target Node Types:</label>
              <select v-model="selectedTargets" multiple class="multi-select">
                <option value="Person">Person</option>
                <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.label }}</option>
              </select>
            </div>
          </div>
          <button type="submit" class="btn-primary">Add Edge Rule</button>
        </div>
      </form>
    </div>
  </div>
</template>

<style scoped>
.settings-workspace {
  max-width: 850px;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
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
}

.settings-nav button.active {
  background: var(--bg-panel);
  color: var(--accent-color);
  font-weight: 600;
}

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

.schema-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  margin-bottom: 1.5rem;
}

.schema-item {
  background: var(--bg-main);
  border: 1px solid var(--border-color);
  padding: 0.75rem 1rem;
  border-radius: 6px;
  font-size: 0.9rem;
}

.fields-tags {
  display: flex;
  gap: 0.4rem;
  margin-top: 0.4rem;
}

.field-tag {
  background: var(--bg-header);
  color: var(--text-secondary);
  font-size: 0.75rem;
  padding: 0.15rem 0.5rem;
  border-radius: 4px;
}

.rule-desc {
  font-size: 0.8rem;
  color: var(--text-secondary);
  margin-top: 0.2rem;
}

.add-form {
  border-top: 1px solid var(--border-color);
  padding-top: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.form-row {
  display: flex;
  gap: 0.75rem;
}

.form-column {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.selectors-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1rem;
}

.multi-select {
  width: 100%;
  height: 90px;
}

.btn-primary {
  background: var(--accent-color);
  color: #fff;
  border: none;
  padding: 0.6rem 1.2rem;
  border-radius: 6px;
  cursor: pointer;
  font-weight: 600;
}

.section-header h3 {
  margin: 0;
  font-size: 1.1rem;
}

.section-header p {
  margin: 0.2rem 0 0;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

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

/* Horizontal Segmented Control */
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
</style>