<script setup lang="ts">
import { useTheme, type ThemeMode } from '../composables/useTheme';
import Icon from '../components/Icon.vue';

const { theme, setTheme } = useTheme();

const options: { mode: ThemeMode; label: string; icon: string }[] = [
  { mode: 'system', label: 'System', icon: 'monitor' },
  { mode: 'dark', label: 'Dark', icon: 'moon' },
  { mode: 'light', label: 'Light', icon: 'sun' },
];
</script>

<template>
  <div class="settings-workspace">
    <div class="section-card">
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
            v-for="opt in options"
            :key="opt.mode"
            :class="['segment-btn', { active: theme === opt.mode }]"
            @click="setTheme(opt.mode)"
          >
            <Icon :name="opt.icon" size="16" />
            <span>{{ opt.label }}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-workspace {
  max-width: 800px;
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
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
  margin-bottom: 1.5rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid var(--border-color);
  color: var(--text-primary);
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