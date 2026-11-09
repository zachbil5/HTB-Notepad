<script lang="ts">
  // What an import would add: open ports per host, with a warning when a
  // host isn't this box's IP.
  import type { ScanPreview } from '../../api';

  interface Props {
    preview: ScanPreview;
    boxIp: string | null;
  }

  let { preview, boxIp }: Props = $props();

  const total = $derived(preview.hosts.reduce((n, h) => n + h.services.length, 0));
</script>

<section class="preview">
  <h3>{total} open port{total === 1 ? '' : 's'} · {preview.format} format</h3>
  {#each preview.hosts as h, i (i)}
    <div class="host">
      <b>{h.ip ?? 'unknown IP'}</b>
      {#if h.hostnames.length}<span class="muted">{h.hostnames.join(', ')}</span>{/if}
      {#if boxIp && h.ip && h.ip !== boxIp}<span class="warn">not this box ({boxIp})</span>{/if}
    </div>
    <table>
      <tbody>
        {#each h.services as s (`${s.port}/${s.proto}`)}
          <tr>
            <td class="port">{s.port}/{s.proto}</td>
            <td class="svc">{s.service}</td>
            <td class="banner">{[s.product, s.version, s.extra].filter(Boolean).join(' ')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/each}
</section>

<style>
  .preview {
    max-height: 240px;
    overflow: auto;
    margin-top: 12px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
  }
  h3 {
    margin: 0 0 8px;
    color: var(--accent);
    font-size: 13px;
  }
  .host {
    display: flex;
    gap: 8px;
    margin: 6px 0 4px;
    font-size: 13px;
  }
  .warn {
    color: var(--danger);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  td {
    padding: 2px 8px 2px 0;
    vertical-align: top;
  }
  .port {
    width: 80px;
    font-family: var(--font-mono);
    color: var(--code);
  }
  .svc {
    width: 110px;
    color: var(--fg-strong);
  }
  .banner {
    color: var(--muted);
  }
</style>
