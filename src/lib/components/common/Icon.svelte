<script lang="ts" module>
  // Small line icons drawn on a 24×24 grid with the current text colour.
  // One home for every icon the UI draws, so they share size and stroke.
  const PATHS = {
    box: 'M12 3 20 7.5v9L12 21 4 16.5v-9L12 3ZM4 7.5l8 4.5 8-4.5M12 12v9',
    book: 'M5 4.5A1.5 1.5 0 0 1 6.5 3H19v15H6.5A1.5 1.5 0 0 0 5 19.5v-15ZM5 19.5A1.5 1.5 0 0 0 6.5 21H19M9 7h6',
    terminal: 'M4 5h16v14H4zM7.5 9.5 10 12l-2.5 2.5M12 15h4',
    bolt: 'M13 3 5 13.5h6L10 21l8-10.5h-6L13 3Z',
    template: 'M8 3h8l4 4v11a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm8 0v4h4M9.5 11h7M9.5 15h7',
    home: 'M4 11 12 4l8 7M6 9.5V20h4.5v-5h3v5H18V9.5',
    sliders: 'M5 7h9M18 7h1M5 17h3M12 17h7M16 5v4M10 15v4',
    trash: 'M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13M10 11v5M14 11v5',
    info: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 11v5.5M12 7.5v.5',
    chart: 'M4 20h16M7 16v-5M12 16V6M17 16v-8',
    cards: 'M5 8.5A1.5 1.5 0 0 1 6.5 7h9A1.5 1.5 0 0 1 17 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-9A1.5 1.5 0 0 1 5 18.5v-10ZM8 4h9.5A1.5 1.5 0 0 1 19 5.5V16',
  } as const;
  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  interface Props {
    name: IconName;
    size?: number;
  }
  let { name, size = 14 }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"><path d={PATHS[name]} /></svg>

<style>
  svg {
    flex-shrink: 0;
  }
</style>
