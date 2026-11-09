<script lang="ts">
  interface Props {
    error: string | null;
    onpick: () => void;
  }

  let { error, onpick }: Props = $props();
</script>

<main class="welcome">
  <h1><span class="accent">HTB</span> Notepad</h1>
  <p>Pick a folder to use as your vault. An empty folder gets the standard layout (boxes, techniques, playbooks…).</p>
  <button class="open" onclick={onpick}>Open vault folder</button>
  <p class="hint">Keep the vault outside cloud-sync folders and never share it with the attack VM.</p>
  {#if error}<p class="error">{error}</p>{/if}
</main>

<style>
  .welcome {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 24px;
    text-align: center;
  }
  h1 {
    margin: 0 0 4px;
    font-size: 34px;
    letter-spacing: 0.5px;
  }
  p {
    max-width: 460px;
    margin: 0;
    color: var(--muted);
  }
  .accent {
    color: var(--accent);
  }
  .open {
    margin-top: 8px;
    padding: 9px 18px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: transparent;
    color: var(--accent);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .open:hover {
    background: var(--accent);
    color: var(--bg);
  }
  .hint {
    font-size: 12.5px;
  }
  .error {
    color: var(--danger);
  }
</style>
