<script lang="ts">
  // Files waiting in the inbox folder. Rejected files (links, wrong type,
  // too large) are listed with the reason and can't be picked.
  import type { InboxStatus } from '$lib/api';

  interface Props {
    inbox: InboxStatus & { path: string };
    /** The file currently previewed, if any. */
    selected: string | null;
    onpick: (file: string) => void;
    onrefresh: () => void;
    onchoose: () => void;
  }

  let { inbox, selected, onpick, onrefresh, onchoose }: Props = $props();

  const fmtSize = (n: number) => (n < 1024 ? `${n} B` : n < 1048576 ? `${(n / 1024).toFixed(1)} KB` : `${(n / 1048576).toFixed(1)} MB`);
</script>

<div class="head">
  <span class="path" title={inbox.path}>{inbox.path}</span>
  <button class="link" onclick={onrefresh}>Refresh</button>
  <button class="link" onclick={onchoose}>Change…</button>
</div>
{#if inbox.error}
  <p class="error">{inbox.error}</p>
{:else if inbox.files.length === 0}
  <p class="hint">Empty. Save nmap or other tool output into the shared folder from your VM.</p>
{:else}
  <ul>
    {#each inbox.files as f (f.name)}
      <li>
        <button
          class="file"
          class:selected={selected === f.name}
          disabled={!!f.rejected}
          title={f.rejected ?? 'Preview'}
          onclick={() => onpick(f.name)}
        >
          <span class="name">{f.name}</span>
          <span class="meta">{f.rejected ?? fmtSize(f.size)}</span>
        </button>
      </li>
    {/each}
  </ul>
  <p class="hint">Files are imported once and then deleted from the inbox.</p>
{/if}

<style>
  .head {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 12.5px;
  }
  .path {
    flex: 1;
    overflow: hidden;
    color: var(--fg);
    font-family: var(--font-mono);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .link {
    padding: 2px 6px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--link);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .error {
    margin: 10px 0 0;
    font-size: 13px;
  }
  ul {
    max-height: 180px;
    overflow: auto;
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
  }
  .file {
    display: flex;
    width: 100%;
    gap: 10px;
    padding: 6px 8px;
    border: 1px solid transparent;
    border-radius: 5px;
    background: none;
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  .file:hover:not(:disabled) {
    background: var(--hover);
  }
  .file.selected {
    border-color: var(--accent-dim);
  }
  .file:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .name {
    flex: 1;
    font-family: var(--font-mono);
    font-size: 12.5px;
  }
  .meta {
    color: var(--muted);
    font-size: 11.5px;
  }
</style>
