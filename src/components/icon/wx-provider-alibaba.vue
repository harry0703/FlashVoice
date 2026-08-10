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
    viewBox="0 0 40 40"
    xmlns="http://www.w3.org/2000/svg"
  >
    <path
      d="M0 20C0 31.0457 8.95431 40 20 40C31.0457 40 40 31.0457 40 20C40 8.95431 31.0457 0 20 0C8.95431 0 0 8.95431 0 20Z"
      fill="#615CED"
    />
    <mask
      id="mask0_9423_5384"
      style="mask-type: luminance"
      maskUnits="userSpaceOnUse"
      x="7"
      y="7"
      width="26"
      height="26"
    >
      <path d="M32.8386 7.39429H7.23792V32.6857H32.8386V7.39429Z" fill="white" />
    </mask>
    <g mask="url(#mask0_9423_5384)">
      <path d="M21.8214 16.7286H29.2214L30.9593 13.7172H23.56L21.8214 16.7286Z" fill="url(#paint0_linear_9423_5384)" />
      <path
        d="M12.8807 13.1143L14.9671 16.7286L21.9214 16.7279L23.6607 13.7171H16.3571L18.095 10.7064L16.1829 7.39429L12.88 13.115L12.8807 13.1143Z"
        fill="url(#paint1_linear_9423_5384)"
      />
      <path
        d="M18.0957 10.7064L16.3572 13.7171H30.9593L29.0465 10.405H21.7465L20.0079 7.39429H16.1836L18.0957 10.7064Z"
        fill="url(#paint2_linear_9423_5384)"
      />
      <path
        d="M16.2335 20.125L12.5335 13.7171H9.0564L12.7564 20.1242L16.2335 20.125Z"
        fill="url(#paint5_linear_9423_5384)"
      />
      <path
        d="M17.5742 29.675L19.6606 26.0607L16.1828 20.0386L12.7056 20.0378L16.3571 26.3628H12.8814L10.9685 29.675H17.5742Z"
        fill="url(#paint6_linear_9423_5384)"
      />
      <path
        d="M12.8814 26.3629H16.3572L9.05716 13.7164L7.14502 17.0293L10.795 23.3521L9.05716 26.3629L10.9693 29.675L12.8814 26.3629Z"
        fill="url(#paint7_linear_9423_5384)"
      />
      <path
        d="M21.9693 23.2664L18.2693 29.6743L20.0079 32.6857L23.7079 26.2778L21.9693 23.2664Z"
        fill="url(#paint10_linear_9423_5384)"
      />
      <path
        d="M29.5686 17.33H25.3965L21.9193 23.3529L23.6572 26.365L27.3086 20.04L29.0472 23.0507H32.8715L29.5686 17.33Z"
        fill="url(#paint11_linear_9423_5384)"
      />
      <path
        d="M29.0472 23.05L27.3086 20.04L20.0079 32.6858H23.8322L27.4822 26.3629H30.9594L32.8722 23.0508L29.0472 23.05Z"
        fill="url(#paint12_linear_9423_5384)"
      />
    </g>
    <defs>
      <linearGradient
        id="paint0_linear_9423_5384"
        x1="29.945"
        y1="16.5148"
        x2="28.6534"
        y2="12.1925"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.5" />
        <stop offset="0.08" stop-color="white" stop-opacity="0.59" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.74" />
        <stop offset="0.37" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.52" stop-color="white" stop-opacity="0.93" />
        <stop offset="0.66" stop-color="white" stop-opacity="0.98" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint1_linear_9423_5384"
        x1="14.2492"
        y1="15.8138"
        x2="20.2119"
        y2="9.59845"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.4" />
        <stop offset="0.02" stop-color="white" stop-opacity="0.54" />
        <stop offset="0.04" stop-color="white" stop-opacity="0.66" />
        <stop offset="0.07" stop-color="white" stop-opacity="0.77" />
        <stop offset="0.1" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.13" stop-color="white" stop-opacity="0.92" />
        <stop offset="0.18" stop-color="white" stop-opacity="0.97" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.99" />
        <stop offset="0.4" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint2_linear_9423_5384"
        x1="16.7894"
        y1="14.4696"
        x2="19.6114"
        y2="5.56979"
        gradientUnits="userSpaceOnUse"
      >
        <stop offset="0.2" stop-color="white" stop-opacity="0.6" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint5_linear_9423_5384"
        x1="11.9918"
        y1="13.1981"
        x2="13.0382"
        y2="20.6803"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.5" />
        <stop offset="0.08" stop-color="white" stop-opacity="0.59" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.74" />
        <stop offset="0.37" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.52" stop-color="white" stop-opacity="0.93" />
        <stop offset="0.66" stop-color="white" stop-opacity="0.98" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint6_linear_9423_5384"
        x1="19.226"
        y1="27.1404"
        x2="10.9701"
        y2="24.4232"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.4" />
        <stop offset="0.02" stop-color="white" stop-opacity="0.54" />
        <stop offset="0.04" stop-color="white" stop-opacity="0.66" />
        <stop offset="0.07" stop-color="white" stop-opacity="0.77" />
        <stop offset="0.1" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.13" stop-color="white" stop-opacity="0.92" />
        <stop offset="0.18" stop-color="white" stop-opacity="0.97" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.99" />
        <stop offset="0.4" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint7_linear_9423_5384"
        x1="16.7901"
        y1="25.6056"
        x2="5.05565"
        y2="23.3495"
        gradientUnits="userSpaceOnUse"
      >
        <stop offset="0.2" stop-color="white" stop-opacity="0.6" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint10_linear_9423_5384"
        x1="18.0953"
        y1="30.4062"
        x2="24.7232"
        y2="28.5503"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.5" />
        <stop offset="0.08" stop-color="white" stop-opacity="0.59" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.74" />
        <stop offset="0.37" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.52" stop-color="white" stop-opacity="0.93" />
        <stop offset="0.66" stop-color="white" stop-opacity="0.98" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint11_linear_9423_5384"
        x1="26.5521"
        y1="17.1666"
        x2="27.3755"
        y2="25.823"
        gradientUnits="userSpaceOnUse"
      >
        <stop stop-color="white" stop-opacity="0.4" />
        <stop offset="0.02" stop-color="white" stop-opacity="0.54" />
        <stop offset="0.04" stop-color="white" stop-opacity="0.66" />
        <stop offset="0.07" stop-color="white" stop-opacity="0.77" />
        <stop offset="0.1" stop-color="white" stop-opacity="0.85" />
        <stop offset="0.13" stop-color="white" stop-opacity="0.92" />
        <stop offset="0.18" stop-color="white" stop-opacity="0.97" />
        <stop offset="0.23" stop-color="white" stop-opacity="0.99" />
        <stop offset="0.4" stop-color="white" />
      </linearGradient>
      <linearGradient
        id="paint12_linear_9423_5384"
        x1="31.8828"
        y1="22.4354"
        x2="21.2614"
        y2="32.6822"
        gradientUnits="userSpaceOnUse"
      >
        <stop offset="0.2" stop-color="white" stop-opacity="0.6" />
        <stop offset="0.8" stop-color="white" />
      </linearGradient>
    </defs>
  </svg>
</template>
