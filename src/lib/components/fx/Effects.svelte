<script lang="ts">
  // The optional effects layer: boot screen on start-up and the flag-capture
  // celebration. Nothing here runs while idle (docs/features.md#effects-and-themes).
  import { untrack } from 'svelte';
  import type { BoxView } from '$lib/api';
  import Boot from './Boot.svelte';
  import Capture from './Capture.svelte';
  import { animate, fx, motionOK } from './prefs.svelte';
  import { startupMark } from '$lib/core/startup';

  interface Props {
    /** The open box, watched for User/Root flipping to owned. */
    box: BoxView | null;
    /** The vault (or the no-vault screen) is ready, so the boot screen can finish. */
    ready: boolean;
    vaultName: string | null;
  }

  let { box, ready, vaultName }: Props = $props();

  let booting = $state(fx.boot && motionOK());
  let capture = $state<{ id: number; kind: 'user' | 'root'; box: string } | null>(null);

  /** Play the capture animation (respects the effects and reduced-motion settings). */
  export function celebrate(kind: 'user' | 'root', name: string) {
    if (animate()) capture = { id: Date.now(), kind, box: name };
  }

  // Celebrate a milestone flipping to owned on the open box, however it got
  // there (header click, loot flag auto-tick, or a hand edit of box.md).
  let lastOwn: { name: string; user: boolean; root: boolean } | null = null;
  $effect(() => {
    if (!box) return;
    const cur = { name: box.meta.name, user: !!box.meta.userOwned, root: !!box.meta.rootOwned };
    const prev = lastOwn;
    lastOwn = cur;
    if (!prev || prev.name !== cur.name) return;
    const kind = cur.root && !prev.root ? 'root' : cur.user && !prev.user ? 'user' : null;
    if (kind) untrack(() => celebrate(kind, cur.name));
  });
</script>

{#if booting}
  <Boot
    {ready}
    {vaultName}
    ondone={() => {
      booting = false;
      startupMark('boot:done');
    }}
  />
{/if}
{#if capture}
  {#key capture.id}
    <Capture kind={capture.kind} box={capture.box} ondone={() => (capture = null)} />
  {/key}
{/if}
