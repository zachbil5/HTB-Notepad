<script lang="ts">
  // The "?" sheet: every keyboard shortcut, grouped by where it works. Read
  // from the same table the key handler uses (shortcuts.ts).
  import { SHORTCUTS, type Shortcut } from './shortcuts';

  const groups = [...new Set(SHORTCUTS.map((s) => s.group))].map((g) => ({ name: g, items: SHORTCUTS.filter((s) => s.group === g) as Shortcut[] }));
</script>

<div class="sheet">
  {#each groups as g (g.name)}
    <section>
      <h3>{g.name}</h3>
      <dl>
        {#each g.items as s (s.keys)}
          <dt><kbd>{s.keys}</kbd></dt>
          <dd>{s.label}</dd>
        {/each}
      </dl>
    </section>
  {/each}
  <p class="note">On a Mac, Cmd works wherever Ctrl is listed.</p>
</div>

<style>
  .sheet {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 4px 28px;
    padding: 4px 20px 16px;
    font-size: 13px;
  }
  h3 {
    margin: 10px 0 6px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.5px;
    text-transform: uppercase;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 5px 12px;
    margin: 0;
  }
  dt {
    white-space: nowrap;
  }
  dd {
    margin: 0;
    color: var(--fg);
  }
  kbd {
    padding: 1px 6px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
  .note {
    grid-column: 1 / -1;
    margin: 10px 0 0;
    color: var(--muted);
    font-size: 12px;
  }
</style>
