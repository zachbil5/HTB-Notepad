<script lang="ts">
  // Copyable target details under the box title: IP, hostnames, the
  // /etc/hosts command and box variables.
  import type { BoxMeta } from '$lib/api';
  import { createCopier } from '$lib/util/copier.svelte';

  interface Props {
    meta: BoxMeta;
    /** The profile's HOSTS_CMD rendered in Rust with validated IP/hostnames. */
    hostsCmd: string | null;
    /** No IP yet: the chip opens the edit dialog instead. */
    onedit: () => void;
  }

  let { meta, hostsCmd, onedit }: Props = $props();

  const copier = createCopier();
  const names = $derived([meta.domain, ...meta.hosts].filter((h): h is string => !!h));
</script>

<div class="chips">
  {#if meta.ip}
    <button class="chip" title="Copy IP" onclick={() => copier.copy('ip', meta.ip!)}>
      <span class="k">IP</span><span class="v">{copier.is('ip') ? 'copied' : meta.ip}</span>
    </button>
  {:else}
    <button class="chip missing" onclick={onedit}><span class="k">IP</span><span class="v">set target IP</span></button>
  {/if}
  {#each names as h (h)}
    <button class="chip" title="Copy hostname" onclick={() => copier.copy(`h:${h}`, h)}>
      <span class="v">{copier.is(`h:${h}`) ? 'copied' : h}</span>
    </button>
  {/each}
  {#if hostsCmd}
    <button class="chip" title={hostsCmd} onclick={() => copier.copy('hosts', hostsCmd)}>
      <span class="k">/etc/hosts</span><span class="v">{copier.is('hosts') ? 'copied' : 'copy line'}</span>
    </button>
  {/if}
  {#each Object.entries(meta.vars) as [k, v] (k)}
    <button class="chip" title="Copy value of {k}" onclick={() => copier.copy(`v:${k}`, v)}>
      <span class="k">{k}</span><span class="v">{copier.is(`v:${k}`) ? 'copied' : v}</span>
    </button>
  {/each}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  .chip {
    display: inline-flex;
    overflow: hidden;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--bg);
    font-family: var(--font-mono);
    font-size: 12px;
    cursor: pointer;
  }
  .chip span {
    padding: 3px 8px;
  }
  .chip .k {
    background: var(--hover);
    color: var(--muted);
  }
  .chip .v {
    color: var(--code);
  }
  .chip:hover {
    border-color: var(--accent-dim);
  }
  .chip.missing .v {
    color: var(--muted);
    font-style: italic;
  }
</style>
