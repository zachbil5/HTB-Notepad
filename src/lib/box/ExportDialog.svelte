<script lang="ts">
  import { api, errorMessage, type BoxView, type ExportOptions, type ExportPreview } from '../api';

  interface Props {
    box: BoxView;
    /** Mark the box retired (only after the user confirms it is retired on HTB). */
    onmarkretired: () => Promise<void>;
    onsaved: (path: string) => void;
    oncancel: () => void;
  }

  let { box, onmarkretired, onsaved, oncancel }: Props = $props();

  let options = $state<ExportOptions>({ services: true, timeline: false, retro: true });
  let preview = $state<ExportPreview | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let confirmRetired = $state(false);

  const retired = $derived(box.meta.retired);

  $effect(() => {
    const opts = { ...options };
    if (!retired) return;
    let stale = false;
    api
      .exportPreview(box.meta.name, opts)
      .then((p) => !stale && ((preview = p), (error = null)))
      .catch((e) => !stale && (error = errorMessage(e)));
    return () => (stale = true);
  });

  async function save() {
    busy = true;
    try {
      const path = await api.exportSave(box.meta.name, options);
      if (path) onsaved(path);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }

  const words = $derived(preview ? preview.text.split(/\s+/).filter(Boolean).length : 0);
</script>

<div class="export">
  {#if !retired}
    <div class="guard">
      <p><b>{box.meta.name}</b> is not marked as retired.</p>
      <p class="muted">
        Hack The Box doesn't allow publishing writeups for active machines, so export is only available for retired boxes.
        Keep working in your private notes until then.
      </p>
      <label class="check">
        <input type="checkbox" bind:checked={confirmRetired} />
        <span>I've checked: {box.meta.name} is retired on Hack The Box</span>
      </label>
      <footer>
        <button class="ghost" onclick={oncancel}>Close</button>
        <button class="secondary" disabled={!confirmRetired} onclick={onmarkretired}>Mark retired</button>
      </footer>
    </div>
  {:else}
    <div class="opts">
      <label class="check"><input type="checkbox" checked disabled /><span>Box notes</span></label>
      <label class="check"><input type="checkbox" bind:checked={options.services} /><span>Service notes</span></label>
      <label class="check"><input type="checkbox" bind:checked={options.retro} disabled={!box.retro} /><span>Retrospective{box.retro ? '' : ' (none yet)'}</span></label>
      <label class="check"><input type="checkbox" bind:checked={options.timeline} /><span>Timeline</span></label>
    </div>
    <p class="muted small">
      Never included: loot.md. Redacted everywhere: every password, hash, cracked value and flag from your loot, plus
      private keys, crypt/Kerberos/NetNTLM hashes and hex hashes or flags, even if they aren't in your loot.
    </p>
    {#if preview}
      <div class="meta">
        <span>{words} words</span>
        <span class:hot={preview.redactions > 0}>
          {preview.redactions} value{preview.redactions === 1 ? '' : 's'} redacted{preview.kinds.length
            ? ` (${preview.kinds.map(([k, n]) => `${k} ×${n}`).join(', ')})`
            : ''}
        </span>
      </div>
      {#if preview.warnings.length}
        <div class="warnings" role="note">
          <b>Check before publishing:</b>
          <ul>
            {#each preview.warnings as w (w)}<li>{w}</li>{/each}
          </ul>
        </div>
      {/if}
      <pre class="preview">{preview.text}</pre>
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
    <footer>
      <button class="ghost" onclick={oncancel}>Cancel</button>
      <button class="primary" disabled={!preview || busy} onclick={save}>Save as…</button>
    </footer>
  {/if}
</div>

<style>
  .export {
    padding: 4px 20px 16px;
    font-size: 13px;
  }
  .guard p {
    margin: 0 0 8px;
    line-height: 1.5;
  }
  .muted {
    color: var(--muted);
  }
  .warnings {
    margin: 0 0 8px;
    padding: 8px 10px;
    border: 1px solid color-mix(in srgb, var(--danger) 45%, transparent);
    border-radius: 6px;
    background: color-mix(in srgb, var(--danger) 8%, transparent);
    font-size: 12px;
  }
  .warnings ul {
    margin: 4px 0 0;
    padding-left: 18px;
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  .small {
    font-size: 12px;
    line-height: 1.5;
  }
  .opts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    margin-bottom: 8px;
  }
  .check {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--fg);
    cursor: pointer;
  }
  .meta {
    display: flex;
    gap: 14px;
    margin: 8px 0 6px;
    color: var(--muted);
    font-size: 12px;
  }
  .hot {
    color: var(--accent);
  }
  .preview {
    max-height: 340px;
    overflow: auto;
    margin: 0;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 11.5px;
    white-space: pre-wrap;
  }
  .error {
    color: var(--danger);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
  .ghost,
  .secondary,
  .primary {
    padding: 7px 14px;
    border-radius: 5px;
    font: inherit;
    cursor: pointer;
  }
  .ghost {
    border: 0;
    background: none;
    color: var(--muted);
  }
  .ghost:hover {
    background: var(--hover);
    color: var(--fg);
  }
  .secondary {
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--fg);
  }
  .secondary:hover:not(:disabled) {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .primary {
    border: 1px solid var(--accent);
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
  .primary:disabled,
  .secondary:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
