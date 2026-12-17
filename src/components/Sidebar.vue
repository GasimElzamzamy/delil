<script setup lang="ts">
import { ref } from 'vue';
import Icon from './Icon.vue';

export type TabType = 'dashboard' | 'map' | 'entities' | 'relationships' | 'data' | 'settings';

defineProps<{
  activeTab: TabType;
}>();

const emit = defineEmits<{
  (e: 'select-tab', tab: TabType): void;
}>();

const isCollapsed = ref(false);
</script>

<template>
  <aside :class="['sidebar', { collapsed: isCollapsed }]">
    <div class="sidebar-header">
      <div v-if="!isCollapsed" class="brand">
        <Icon name="brand" size="20" class="brand-logo" />
        <span class="brand-name">Delil</span>
      </div>
      <button class="toggle-btn" @click="isCollapsed = !isCollapsed"
        :title="isCollapsed ? 'Expand Sidebar' : 'Collapse Sidebar'">
        <Icon :name="isCollapsed ? 'chevron-right' : 'chevron-left'" size="16" />
      </button>
    </div>

    <nav class="nav-menu">
      <button :class="['nav-item', { active: activeTab === 'dashboard' }]" @click="emit('select-tab', 'dashboard')"
        :title="isCollapsed ? 'Dashboard' : ''">
        <Icon name="dashboard" size="18" />
        <span v-if="!isCollapsed" class="label">Dashboard</span>
      </button>

      <button :class="['nav-item', { active: activeTab === 'map' }]" @click="emit('select-tab', 'map')"
        :title="isCollapsed ? 'Network Map' : ''">
        <Icon name="map" size="18" />
        <span v-if="!isCollapsed" class="label">Network Map</span>
      </button>

      <button :class="['nav-item', { active: activeTab === 'entities' }]" @click="emit('select-tab', 'entities')"
        :title="isCollapsed ? 'Entities' : ''">
        <Icon name="entities" size="18" />
        <span v-if="!isCollapsed" class="label">Entities</span>
      </button>

      <button :class="['nav-item', { active: activeTab === 'relationships' }]"
        @click="emit('select-tab', 'relationships')" :title="isCollapsed ? 'Relationships' : ''">
        <Icon name="relationships" size="18" />
        <span v-if="!isCollapsed" class="label">Relationships</span>
      </button>

      <button :class="['nav-item', { active: activeTab === 'data' }]" @click="emit('select-tab', 'data')"
        :title="isCollapsed ? 'Data & Reports' : ''">
        <Icon name="database" size="18" />
        <span v-if="!isCollapsed" class="label">Data & Reports</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <button :class="['nav-item', { active: activeTab === 'settings' }]" @click="emit('select-tab', 'settings')"
        :title="isCollapsed ? 'Settings' : ''">
        <Icon name="settings" size="18" />
        <span v-if="!isCollapsed" class="label">Settings</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 240px;
  height: 100%;
  background-color: var(--bg-sidebar);
  border-right: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  transition: width 0.2s ease-in-out;
  user-select: none;
}

.sidebar.collapsed {
  width: 64px;
}

.sidebar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  border-bottom: 1px solid var(--border-color);
  min-height: 57px;
  box-sizing: border-box;
}

.sidebar.collapsed .sidebar-header {
  justify-content: center;
  padding: 1rem 0;
}

.brand {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-weight: 700;
  color: var(--text-primary);
}

.brand-logo {
  color: var(--accent-color);
}

.toggle-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  cursor: pointer;
  padding: 0.3rem;
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.toggle-btn:hover {
  background: var(--bg-header);
  color: var(--text-primary);
}

.nav-menu {
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
  padding: 0.75rem 0.5rem;
  flex: 1;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.65rem 0.85rem;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 0.9rem;
  cursor: pointer;
  width: 100%;
  transition: background 0.15s, color 0.15s;
}

.nav-item:hover {
  background: var(--bg-header);
  color: var(--text-primary);
}

.nav-item.active {
  background: var(--accent-color);
  color: #ffffff;
  font-weight: 600;
}

.sidebar.collapsed .nav-item {
  justify-content: center;
  padding: 0.65rem 0;
}

.sidebar-footer {
  padding: 0.5rem;
  border-top: 1px solid var(--border-color);
}
</style>