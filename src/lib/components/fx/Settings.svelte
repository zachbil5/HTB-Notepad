<script lang="ts">
  import { THEMES, fx, motion, motionOK, setFx } from './prefs.svelte';

  interface Props {
    /** Play the capture animation once so you can see the current settings. */
    onpreview: (kind: 'user' | 'root') => void;
  }
  let { onpreview }: Props = $props();
</script>

<div class="settings">
  <fieldset>
    <legend>Theme</legend>
    <div class="themes">
      {#each THEMES as t (t.id)}
        <label class="theme" class:on={fx.theme === t.id}>
          <input type="radio" name="theme" value={t.id} checked={fx.theme === t.id} onchange={() => setFx({ theme: t.id })} />
          <span class="swatch" style:background={t.accent}></span>
          {t.label}
        </label>
      {/each}
    </div>
  </fieldset>

  <fieldset>
    <legend>Effects</legend>
    <label class="row">
      <input type="checkbox" checked={fx.effects} onchange={(e) => setFx({ effects: e.currentTarget.checked })} />
      <span>Flag-capture animation and PWNED stamp</span>
    </label>
    <label class="row">
      <input type="checkbox" checked={fx.boot} onchange={(e) => setFx({ boot: e.currentTarget.checked })} />
      <span>Boot screen on start-up</span>
    </label>
    <label class="row">
      <input type="checkbox" checked={fx.scanlines} onchange={(e) => setFx({ scanlines: e.currentTarget.checked })} />
      <span>CRT scanlines (static)</span>
    </label>
    {#if motion.reduced}
      <p class="note">Windows has animation effects turned off, so animations are skipped. The stamp and themes still apply.</p>
      <label class="row">
        <input
          type="checkbox"
          checked={fx.ignoreReducedMotion}
          onchange={(e) => setFx({ ignoreReducedMotion: e.currentTarget.checked })}
        />
        <span>Play effects anyway</span>
      </label>
    {/if}
    <div class="preview">
      <button type="button" onclick={() => onpreview('user')} disabled={!fx.effects || !motionOK()}>Preview user</button>
      <button type="button" onclick={() => onpreview('root')} disabled={!fx.effects || !motionOK()}>Preview root</button>
    </div>
  </fieldset>
  <p class="note">Saved on this computer only, not in the vault.</p>
</div>

<style>
  .settings {
    padding: 4px 20px 18px;
  }
  fieldset {
    margin: 0 0 14px;
    padding: 0;
    border: 0;
  }
  legend {
    margin-bottom: 8px;
    color: var(--muted);
    font-size: 11.5px;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }
  .theme {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    cursor: pointer;
  }
  .theme.on {
    border-color: var(--accent);
    color: var(--fg-strong);
  }
  .theme input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .theme:has(input:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .swatch {
    width: 14px;
    height: 14px;
    border-radius: 50%;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    cursor: pointer;
  }
  .row input {
    accent-color: var(--accent);
  }
  .note {
    margin: 6px 0 0;
    color: var(--muted);
    font-size: 12px;
  }
  .preview {
    display: flex;
    gap: 6px;
    margin-top: 10px;
  }
  .preview button {
    padding: 4px 10px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  .preview button:hover:not(:disabled) {
    border-color: var(--accent-dim);
    color: var(--accent);
  }
  .preview button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
