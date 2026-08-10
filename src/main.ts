import { createPinia } from 'pinia';
import { createApp } from 'vue';
import App from './App.vue';
import './assets/main.css';
import './assets/custom.css';
import { useAppInfoStore, useConfigStore } from '@/stores';
import { FileUtils } from './lib/utils';

// Create the Vue application before initializing stores that require an active Pinia instance.
const app = createApp(App);

const pinia = createPinia();
app.use(pinia);

// Application metadata must be available before platform-dependent services are initialized.
const appInfoStore = useAppInfoStore();
await appInfoStore.init();

// Initialize application directories before loading persisted configuration.
await FileUtils.init();

const configStore = useConfigStore();
await configStore.init();

app.mount('#app');
