<script setup lang="ts">
defineProps<{
  entityCount: number;
  peopleCount: number;
}>();

const emit = defineEmits<{
  (e: 'navigate', view: string): void;
}>();
</script>

<template>
  <div class="dashboard-grid">
    <!-- Header Summary -->
    <div class="welcome-banner">
      <h2>Strategic Network Radar</h2>
      <p>Local-first relationship analytics & opportunity tracker</p>
    </div>

    <!-- Metrics Cards -->
    <div class="metrics-row">
      <div class="metric-card" @click="emit('navigate', 'entities')">
        <div class="metric-header">
          <span class="icon">🏢</span>
          <span class="title">Organizations</span>
        </div>
        <div class="metric-value">{{ entityCount }}</div>
        <div class="metric-sub">Cataloged entities</div>
      </div>

      <div class="metric-card" @click="emit('navigate', 'people')">
        <div class="metric-header">
          <span class="icon">👥</span>
          <span class="title">Network People</span>
        </div>
        <div class="metric-value">{{ peopleCount }}</div>
        <div class="metric-sub">Mapped contacts</div>
      </div>

      <div class="metric-card" @click="emit('navigate', 'map')">
        <div class="metric-header">
          <span class="icon">🕸️</span>
          <span class="title">Graph Canvas</span>
        </div>
        <div class="metric-value">Active</div>
        <div class="metric-sub">Cytoscape rendering</div>
      </div>
    </div>

    <!-- Quick Action Launcher -->
    <div class="actions-panel">
      <h3>Quick Actions</h3>
      <div class="action-buttons">
        <button @click="emit('navigate', 'entities')">+ New Entity</button>
        <button @click="emit('navigate', 'people')">+ New Person</button>
        <button @click="emit('navigate', 'relationships')">+ Connect Graph Edge</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.dashboard-grid {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
}

.welcome-banner {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  padding: 1.5rem;
  border-radius: 8px;
}

.welcome-banner h2 {
  margin-bottom: 0.25rem;
  color: var(--text-primary);
}

.welcome-banner p {
  color: var(--text-secondary);
  font-size: 0.9rem;
}

.metrics-row {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 1rem;
}

.metric-card {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1.25rem;
  cursor: pointer;
  transition: transform 0.15s ease, border-color 0.15s ease;
}

.metric-card:hover {
  transform: translateY(-2px);
  border-color: var(--accent-color);
}

.metric-header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--text-secondary);
  font-size: 0.9rem;
}

.metric-value {
  font-size: 2rem;
  font-weight: 700;
  color: var(--accent-color);
  margin: 0.5rem 0 0.25rem;
}

.metric-sub {
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.actions-panel {
  background: var(--bg-panel);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 1.5rem;
}

.actions-panel h3 {
  font-size: 1rem;
  margin-bottom: 1rem;
  color: var(--text-primary);
}

.action-buttons {
  display: flex;
  gap: 1rem;
  flex-wrap: wrap;
}

.action-buttons button {
  background: var(--bg-header);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  padding: 0.6rem 1.2rem;
  border-radius: 6px;
  cursor: pointer;
  font-weight: 500;
  transition: background 0.15s, border-color 0.15s;
}

.action-buttons button:hover {
  background: var(--accent-color);
  border-color: var(--accent-color);
  color: #fff;
}
</style>