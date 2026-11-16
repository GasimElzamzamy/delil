<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useDb } from './composables/useDb';

const { entities, loading, loadEntities, addEntity } = useDb();

const name = ref('');
const type = ref('Company');
const location = ref('');

async function handleSubmit() {
  if (!name.value) return;
  await addEntity(name.value, type.value, location.value);
  name.value = '';
  location.value = '';
}

onMounted(() => {
  loadEntities();
});
</script>

<template>
  <main class="container">
    <h1>Delil Network Database</h1>

    <form @submit.prevent="handleSubmit" class="form">
      <input v-model="name" placeholder="Entity Name (e.g. Kocaeli University)" required />
      <select v-model="type">
        <option value="Government">Government Agency</option>
        <option value="University">University</option>
        <option value="Company">Private Company</option>
        <option value="NGO">NGO</option>
        <option value="ResearchCenter">Research Center</option>
      </select>
      <input v-model="location" placeholder="Location (e.g. Izmit / Kocaeli)" />
      <button type="submit">Add Node to Graph</button>
    </form>

    <section class="list">
      <h2>Stored Nodes ({{ entities.length }})</h2>
      <div v-if="loading">Loading database...</div>
      <ul v-else>
        <li v-for="item in entities" :key="item.id">
          <strong>{{ item.name }}</strong> ({{ item.entity_type }}) - {{ item.location || 'No Location' }}
        </li>
      </ul>
    </section>
  </main>
</template>

<style scoped>
.container { max-width: 600px; margin: 2rem auto; font-family: sans-serif; padding: 1rem; }
.form { display: flex; flex-direction: column; gap: 0.8rem; margin-bottom: 2rem; }
input, select, button { padding: 0.6rem; font-size: 1rem; }
button { cursor: pointer; background: #2b6cb0; color: white; border: none; border-radius: 4px; }
</style>