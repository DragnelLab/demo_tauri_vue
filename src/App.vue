<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const nombre = ref('')
const respuesta = ref('')

async function enviarSaludo() {
  if (!nombre.value.trim()) return
  respuesta.value = await invoke<string>('saludar', { nombre: nombre.value })
}
</script>

<template>
  <main style="padding: 2rem; font-family: sans-serif;">
    <h1>Tauri v2 + Vue 3</h1>
    <form @submit.prevent="enviarSaludo" style="display: flex; gap: 0.5rem;">
      <input v-model="nombre" placeholder="Escribe tu nombre..." />
      <button type="submit">Ejecutar comando Rust</button>
    </form>
    <p v-if="respuesta" style="margin-top: 1rem; font-weight: bold;">
      {{ respuesta }}
    </p>
  </main>
</template>