import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { startupMark } from '$lib/core/startup';

// Imports above are evaluated first, so this marks "all modules loaded".
startupMark('modules');
// IPC calls queue until the isolation iframe says it's ready (DESIGN §7).
const onIsolationReady = (e: MessageEvent) => {
  if (e.data !== '__TAURI_ISOLATION_READY__') return;
  startupMark('isolation:ready');
  window.removeEventListener('message', onIsolationReady);
};
window.addEventListener('message', onIsolationReady);

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const app = mount(App, { target });
startupMark('mounted');

export default app;
