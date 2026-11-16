<script setup lang="ts">
import { ref } from 'vue';
import { useTheme, type ThemeMode } from '../composables/useTheme';

defineProps<{
  activeTab: 'entities' | 'people' | 'relationships';
}>();

const emit = defineEmits<{
  (e: 'select-tab', tab: 'entities' | 'people' | 'relationships'): void;
}>();

const isCollapsed = ref(false);
const { theme, setTheme } = useTheme();

function cycleTheme() {
  const modes: ThemeMode[] = ['system', 'dark', 'light'];
  const nextIndex = (modes.indexOf(theme.value) + 1) % modes.length;
  setTheme(modes[nextIndex]);
}
</script>

<template>
  <aside :class="['sidebar', { collapsed: isCollapsed }]">
    <div class="sidebar-header">
      <div v-if="!isCollapsed" class="brand">
        <span class="brand-logo">◆</span>
        <span class="brand-name">Delil</span>
      </div>
      <button class="toggle-btn" @click="isCollapsed = !isCollapsed">
        {{ isCollapsed ? '❯' : '❮' }}
      </button>
    </div>

    <nav class="nav-menu">
      <button 
        :class="['nav-item', { active: activeTab === 'entities' }]" 
        @click="emit('select-tab', 'entities')"
      >
        <span class="icon">🏢</span>
        <span v-if="!isCollapsed" class="label">Entities</span>
      </button>

      <button 
        :class="['nav-item', { active: activeTab === 'people' }]" 
        @click="emit('select-tab', 'people')"
      >
        <span class="icon">👥</span>
        <span v-if="!isCollapsed" class="label">People</span>
      </button>

      <button 
        :class="['nav-item', { active: activeTab === 'relationships' }]" 
        @click="emit('select-tab', 'relationships')"
      >
        <span class="icon">🔗</span>
        <span v-if="!isCollapsed" class="label">Relationships</span>
      </button>
    </nav>

    <div class="sidebar-footer">
      <button class="theme-toggle" @click="cycleTheme" :title="`Current theme: ${theme}`">
        <span class="icon">
          {{ theme === 'system' ? '💻' : theme === 'dark' ? '🌙' : '☀️' }}
        </span>
        <span v-if="!isCollapsed" class="label capitalize">{{ theme }} Theme</span>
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
  padding: 0.3rem 0.5rem;
  border-radius: 4px;
}

.toggle-btn:hover {
  background: var(--bg-header);
  color: var(--text-primary);
}

.nav-menu {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
  padding: 1rem 0.5rem;
  flex: 1;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.75rem 1rem;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 0.95rem;
  cursor: pointer;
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
  padding: 0.75rem 0;
}

.sidebar-footer {
  padding: 0.75rem;
  border-top: 1px solid var(--border-color);
}

.theme-toggle {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.6rem;
  background: transparent;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  color: var(--text-secondary);
  cursor: pointer;
}

.theme-toggle:hover {
  background: var(--bg-header);
  color: var(--text-primary);
}

.capitalize {
  text-transform: capitalize;
}
</style>