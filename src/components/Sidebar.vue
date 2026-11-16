<script setup lang="ts">
import { ref } from 'vue';
import Icon from './Icon.vue';

export type TabType = 'dashboard' | 'map' | 'entities' | 'people' | 'relationships' | 'settings';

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
      <button class="toggle-btn" @click="isCollapsed = !isCollapsed">
        <Icon :name="isCollapsed ? 'chevron-right' : 'chevron-left'" size="16" />
      </button>
    </div>

    <nav class="nav-menu">
      <button 
        :class="['nav-item', { active: activeTab === 'dashboard' }]" 
        @click="emit('select-tab', 'dashboard')"
      >
        <Icon name="dashboard" size="18" />
        <span v-if="!isCollapsed" class="label">Dashboard</span>
      </button>

      <button 
        :class="['nav-item', { active: activeTab === 'map' }]" 
        @click="emit('select-tab', 'map')"
      >
        <Icon name="map" size="18" />
        <span v-if="!isCollapsed" class="label">Network Map</span>
      </button>

      <div class="nav-divider" v-if="!isCollapsed">DIRECTORY</div>

      <button 
        :class="['nav-item', { active: activeTab === 'entities' }]" 
        @click="emit('select-tab', 'entities')"
      >
        <Icon name="entities" size="18" />
        <span v-if="!isCollapsed" class="label">Entities</span>
      </button>

      <button 
        :class="['nav-item', { active: activeTab === 'people' }]" 
        @click="emit('select-tab', 'people')"
      >
        <Icon name="people" size="18" />
        <span v-if="!isCollapsed" class="label">People</span>
      </button>

      <div class="nav-divider" v-if="!isCollapsed">GRAPH</div>

      <button 
        :class="['nav-item', { active: activeTab === 'relationships' }]" 
        @click="emit('select-tab', 'relationships')"
      >
        <Icon name="relationships" size="18" />
        <span v-if="!isCollapsed" class="label">Relationships</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <button 
        :class="['nav-item', { active: activeTab === 'settings' }]" 
        @click="emit('select-tab', 'settings')"
      >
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

.nav-divider {
  font-size: 0.65rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  color: var(--text-secondary);
  padding: 0.75rem 0.75rem 0.25rem;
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