<template>
  <router-view />
</template>

<script setup>
</script>

<style>
html {
    background-color: #fcf8ec;
}

:root {
    --safe-area-inset-top: env(safe-area-inset-top, 0px);
    --safe-area-inset-bottom: env(safe-area-inset-bottom, 0px);
    --safe-area-inset-left: env(safe-area-inset-left, 0px);
    --safe-area-inset-right: env(safe-area-inset-right, 0px);
}

/*
 * Push body content below the status bar.
 * NOTE: Apply padding to <body>, NOT <html>.
 * <html> is the root element — padding on it does NOT reliably
 * prevent WebView content from drawing behind system bars.
 *
 * If you want the status bar area to have a dark background
 * (so Android switches to light status bar icons), set
 * body { background: #1a1a2e; } and give #app a lighter bg.
 */

body {
    /*
   * Apply safe-area padding to <body> instead of <html>.
   * <html> is the root element — padding on it does NOT reliably
   * prevent WebView content from drawing behind system bars.
   * <body> is a regular block element and padding here works
   * correctly in all browsers / WebViews.
   */
    margin: 0;
    padding-top: var(--safe-area-inset-top);
    padding-bottom: var(--safe-area-inset-bottom);
    padding-left: var(--safe-area-inset-left);
    padding-right: var(--safe-area-inset-right);
    min-height: 100dvh;
    box-sizing: border-box;
    background: #ffffff;
}

*,
*::before,
*::after {
    box-sizing: inherit;
}

</style>