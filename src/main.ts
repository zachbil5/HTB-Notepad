import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { startupMark } from '$lib/core/startup';

// Imports above are evaluated first, so this marks "all modules loaded".
startupMark('modules');

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');

const app = mount(App, { target });
startupMark('mounted');

export default app;
