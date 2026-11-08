<script lang="ts">
  // Short terminal boot sequence shown over the app while it starts. The app
  // loads underneath; this never delays it by more than ~1 s, any key or click
  // skips it, and it is removed (timers cleared) as soon as it finishes.
  import { onMount } from 'svelte';

  interface Props {
    /** Set once the vault (or the no-vault screen) is ready. */
    ready: boolean;
    vaultName: string | null;
    ondone: () => void;
  }
  let { ready, vaultName, ondone }: Props = $props();

  const LINES = ['hardened vault editor', 'isolation bridge', 'search index', 'playbooks'];
  const STEP_MS = 110;
  const MAX_MS = 2500;

  let count = $state(0);
  let leaving = $state(false);
  const typed = $derived(count >= LINES.length);

  let finishTimer: ReturnType<typeof setTimeout> | undefined;
  function finish() {
    if (leaving) return;
    leaving = true;
    finishTimer = setTimeout(ondone, 220);
  }

  $effect(() => {
    if (typed && ready && !leaving) {
      const t = setTimeout(finish, 280);
      return () => clearTimeout(t);
    }
  });

  onMount(() => {
    const tick = setInterval(() => {
      count++;
      if (count >= LINES.length) clearInterval(tick);
    }, STEP_MS);
    const cap = setTimeout(finish, MAX_MS);
    const skip = (e: Event) => {
      e.preventDefault();
      e.stopPropagation();
      finish();
    };
    window.addEventListener('keydown', skip, { capture: true });
    window.addEventListener('pointerdown', skip, { capture: true });
    return () => {
      clearInterval(tick);
      clearTimeout(cap);
      clearTimeout(finishTimer);
      window.removeEventListener('keydown', skip, { capture: true });
      window.removeEventListener('pointerdown', skip, { capture: true });
    };
  });
</script>

<div class="boot" class:leaving aria-hidden="true">
  <pre class="term"><span class="brand"><b>HTB</b> Notepad</span>
{#each LINES.slice(0, count) as l (l)}<span class="ok">[  ok  ]</span> {l}
{/each}{#if typed && ready}<span class="prompt">&gt;</span> {vaultName ? `vault ${vaultName}` : 'no vault open'}<span class="cursor">█</span>{:else}<span class="cursor">█</span>{/if}</pre>
  <div class="skip">any key to skip</div>
</div>

<style>
  .boot {
    position: fixed;
    inset: 0;
    z-index: 2000;
    display: grid;
    place-items: center;
    background: var(--bg);
    transition: opacity 220ms ease-in;
  }
  .boot.leaving {
    opacity: 0;
  }
  .term {
    min-width: 320px;
    min-height: 150px;
    margin: 0;
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 13.5px;
    line-height: 1.7;
  }
  .brand {
    color: var(--fg-strong);
    font-size: 18px;
  }
  .brand b {
    color: var(--accent);
  }
  .ok {
    color: var(--accent);
  }
  .prompt {
    color: var(--accent);
  }
  .cursor {
    margin-left: 2px;
    color: var(--accent);
    animation: blink 0.9s steps(1) 3;
  }
  .skip {
    position: fixed;
    bottom: 18px;
    color: var(--muted);
    font-size: 11.5px;
  }
  @keyframes blink {
    50% {
      opacity: 0;
    }
  }
</style>
