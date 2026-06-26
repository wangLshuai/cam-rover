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

<style>
/*
 * ============================================================
 * Safe-area handling — pure frontend, no Kotlin required
 * ============================================================
 *
 * HOW IT WORKS
 *   MainActivity.kt calls enableEdgeToEdge() → the system draws
 *   the app behind the status bar & nav bar (edge-to-edge mode).
 *   The meta viewport-fit=cover tells the browser to stretch into
 *   the unsafe region. CSS env(safe-area-inset-*) then gives us
 *   the exact pixel dimensions of the bars so we can pad our
 *   content out of their way.
 *
 * HOW TO DETECT FULLSCREEN (from JS)
 *   const top = getComputedStyle(document.documentElement)
 *                .getPropertyValue('--safe-area-inset-top');
 *   if (parseFloat(top) > 0) {
 *     // app is in edge-to-edge / fullscreen mode
 *     // status bar is overlapping the viewport
 *   }
 *
 * BROWSER SUPPORT
 *   - Android WebView 100+ (Chrome 100+, 2022+) ✅
 *   - iOS Safari 11+ ✅
 *   - Chrome/Edge desktop PWA ✅
 *   - Older Android WebView: env() falls back to 0px (graceful)
 */

:root {
  --safe-area-inset-top:    env(safe-area-inset-top, 0px);
  --safe-area-inset-bottom: env(safe-area-inset-bottom, 0px);
  --safe-area-inset-left:   env(safe-area-inset-left, 0px);
  --safe-area-inset-right:  env(safe-area-inset-right, 0px);
}

/* -- Push body content below the status bar ---------------------- */
html {
  padding-top:    var(--safe-area-inset-top);
  padding-bottom: var(--safe-area-inset-bottom);
  padding-left:   var(--safe-area-inset-left);
  padding-right:  var(--safe-area-inset-right);
  min-height: 100dvh;
  box-sizing: border-box;

  /*
   * Dark background on html (only visible in the padding area
   * behind the status bar). Android reads this and switches to
   * light status bar icons. The body gets its own light bg below.
   */
  /* background: #1a1a2e;   ← match your theme's dark color */
}

body {
  margin: 0;
  background: #ffffff;   /* ← your actual page background */
}

*, *::before, *::after {
  box-sizing: inherit;
}

/* -- Utility classes for fixed/sticky elements ------------------- */
.safe-top         { top: var(--safe-area-inset-top); }
.safe-bottom      { bottom: var(--safe-area-inset-bottom); }
.safe-left        { left: var(--safe-area-inset-left); }
.safe-right       { right: var(--safe-area-inset-right); }
.safe-pt          { padding-top: var(--safe-area-inset-top); }
.safe-pb          { padding-bottom: var(--safe-area-inset-bottom); }
.safe-mt          { margin-top: var(--safe-area-inset-top); }
</style>