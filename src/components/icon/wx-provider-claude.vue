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
    :class="customClass"
    viewBox="0 0 41 41"
    fill="currentColor"
    xmlns="http://www.w3.org/2000/svg"
  >
    <g clip-path="url(#clip0_9423_5611)">
      <path
        d="M0.5 20.5C0.5 25.8043 2.60714 30.8914 6.35786 34.6421C10.1086 38.3929 15.1957 40.5 20.5 40.5C25.8043 40.5 30.8914 38.3929 34.6421 34.6421C38.3929 30.8914 40.5 25.8043 40.5 20.5C40.5 15.1957 38.3929 10.1086 34.6421 6.35786C30.8914 2.60714 25.8043 0.5 20.5 0.5C15.1957 0.5 10.1086 2.60714 6.35786 6.35786C2.60714 10.1086 0.5 15.1957 0.5 20.5Z"
        fill="#CB785F"
      />
      <path
        d="M26.0251 11.6884H22.2004L29.1752 29.3115H33L26.0251 11.6884ZM14.9749 11.6884L8 29.3116H11.9002L13.3266 25.6107H20.6236L22.05 29.3116H25.9502L18.9753 11.6884H14.9749ZM14.5883 22.3378L16.9751 16.1444L19.362 22.3378H14.5883Z"
        fill="#191919"
      />
    </g>
    <defs>
      <clipPath id="clip0_9423_5611">
        <rect width="40" height="40" fill="white" transform="translate(0.5 0.5)" />
      </clipPath>
    </defs>
  </svg>
</template>
