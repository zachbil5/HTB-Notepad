<script lang="ts">
  // Flag-capture celebration: the title "decrypts" out of noise, glitches once,
  // and (for root) a PWNED stamp lands. It never takes focus or blocks clicks,
  // and it removes itself after ~2.5 s, so nothing keeps running afterwards.
  import { onMount } from 'svelte';

  interface Props {
    kind: 'user' | 'root';
    box: string;
    ondone: () => void;
  }
  let { kind, box, ondone }: Props = $props();

  const target = $derived(kind === 'root' ? 'ROOT OWNED' : 'USER OWNED');
  const GLYPHS = '!<>-_\\/[]{}=+*^?#0123456789ABCDEF';
  const DECODE_MS = 750;
  const HOLD_MS = 2000;
  const FADE_MS = 400;

  let el: HTMLDivElement;
  let shown = $state('');
  let stage = $state<'decode' | 'glitch' | 'hold' | 'out'>('decode');

  onMount(() => {
    // A manual popover joins the browser's top layer, above any open <dialog>
    // (Settings' preview buttons sit in one); no z-index can get above a modal.
    el.showPopover();
    const text = target;
    const start = performance.now();
    // Each character settles at its own time, left to right.
    const settleAt = [...text].map((_, i) => 120 + (i * (DECODE_MS - 120)) / text.length);
    let raf = 0;
    const frame = (now: number) => {
      const t = now - start;
      let out = '';
      for (let i = 0; i < text.length; i++) {
        out += t >= settleAt[i] || text[i] === ' ' ? text[i] : GLYPHS[(Math.random() * GLYPHS.length) | 0];
      }
      shown = out;
      if (t < DECODE_MS) raf = requestAnimationFrame(frame);
      else stage = 'glitch';
    };
    raf = requestAnimationFrame(frame);

    const timers = [
      setTimeout(() => (stage = 'hold'), DECODE_MS + 350),
      setTimeout(() => (stage = 'out'), HOLD_MS),
      setTimeout(ondone, HOLD_MS + FADE_MS),
    ];
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && ondone();
    window.addEventListener('keydown', onKey);
    return () => {
      cancelAnimationFrame(raf);
      timers.forEach(clearTimeout);
      window.removeEventListener('keydown', onKey);
    };
  });
</script>

<div class="capture {stage} {kind}" role="status" popover="manual" bind:this={el}>
  <span class="sr">{box}: {kind} flag captured</span>
  <div class="card" aria-hidden="true">
    <div class="sub">{box} <span class="sep">//</span> {kind} flag</div>
    <div class="title" data-text={shown}>{shown}</div>
    {#if kind === 'root' && stage !== 'decode'}
      <div class="stamp">PWNED</div>
    {/if}
  </div>
</div>

<style>
  .capture {
    position: fixed;
    inset: 0;
    /* Undo the popover defaults (centred, fit-content, bordered box). */
    width: auto;
    height: auto;
    margin: 0;
    padding: 0;
    border: 0;
    overflow: visible;
    color: inherit;
    display: grid;
    place-items: center;
    pointer-events: none;
    background: radial-gradient(ellipse at center, rgba(0, 0, 0, 0.55), rgba(0, 0, 0, 0.15) 70%);
    animation: fade-in 180ms ease-out both;
  }
  .capture.out {
    animation: fade-out 400ms ease-in both;
  }
  .card {
    position: relative;
    padding: 22px 40px 26px;
    border: 1px solid var(--accent-dim);
    border-radius: 10px;
    background: color-mix(in srgb, var(--bg) 92%, transparent);
    box-shadow:
      0 0 0 1px rgba(0, 0, 0, 0.4),
      0 0 40px color-mix(in srgb, var(--accent) 25%, transparent);
    text-align: center;
  }
  .sub {
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 12.5px;
    letter-spacing: 1px;
  }
  .sep {
    color: var(--accent-dim);
  }
  .title {
    position: relative;
    margin-top: 6px;
    color: var(--accent);
    font-family: var(--font-mono);
    font-size: 40px;
    font-weight: 700;
    letter-spacing: 4px;
    white-space: pre;
    text-shadow: 0 0 18px color-mix(in srgb, var(--accent) 55%, transparent);
  }
  /* Two offset copies, clipped into bands, give the one-shot glitch. */
  .glitch .title::before,
  .glitch .title::after {
    content: attr(data-text);
    position: absolute;
    inset: 0;
    white-space: pre;
  }
  .glitch .title::before {
    color: #ff3d6e;
    animation: glitch-a 350ms steps(2, end) both;
  }
  .glitch .title::after {
    color: #3de0ff;
    animation: glitch-b 350ms steps(2, end) both;
  }
  .stamp {
    position: absolute;
    right: -26px;
    top: -18px;
    padding: 2px 12px;
    border: 3px solid #ff3d3d;
    border-radius: 6px;
    color: #ff3d3d;
    font-family: var(--font-mono);
    font-size: 22px;
    font-weight: 800;
    letter-spacing: 3px;
    transform: rotate(-14deg);
    animation: slam 260ms cubic-bezier(0.2, 1.6, 0.4, 1) both;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  @keyframes fade-out {
    to {
      opacity: 0;
    }
  }
  @keyframes glitch-a {
    0% {
      clip-path: inset(10% 0 60% 0);
      transform: translate(-4px, 0);
    }
    50% {
      clip-path: inset(55% 0 20% 0);
      transform: translate(3px, 0);
    }
    100% {
      clip-path: inset(100% 0 0 0);
      transform: none;
    }
  }
  @keyframes glitch-b {
    0% {
      clip-path: inset(65% 0 5% 0);
      transform: translate(4px, 0);
    }
    50% {
      clip-path: inset(20% 0 55% 0);
      transform: translate(-3px, 0);
    }
    100% {
      clip-path: inset(100% 0 0 0);
      transform: none;
    }
  }
  @keyframes slam {
    from {
      opacity: 0;
      transform: rotate(-14deg) scale(2.4);
    }
  }
</style>
