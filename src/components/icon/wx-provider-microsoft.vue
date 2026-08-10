<script setup lang="ts">
defineProps({
  size: { type: [Number, String], default: 24 },
  color: { type: String, default: '' },
  customClass: { type: String, default: '' },
});
</script>
<template>
  <svg
    :width="size"
    :height="size"
    fill="currentColor"
    :class="customClass"
    viewBox="0 0 1024 1024"
    version="1.1"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path d="M493.0048 492.9536H128.0512V128H493.056v364.9536z" fill="#F1511B"></path>
    <path d="M895.9488 492.9536H530.944V128H896v364.9536z" fill="#80CC28"></path>
    <path d="M493.0048 896H128v-364.9024H493.056V896z" fill="#00ADEF"></path>
    <path d="M895.8976 896h-364.9024v-364.9024h364.9024V896z" fill="#FBBC09"></path>
  </svg>
</template>
