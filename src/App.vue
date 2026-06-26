<!-- src/App.vue -->
<template>
  <button @click="increment">Count is {{ count }}</button>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { info, error } from '@tauri-apps/plugin-log';
const count = ref(0)

async function increment()
{
  count.value++
  await info('count.value')
}


</script>