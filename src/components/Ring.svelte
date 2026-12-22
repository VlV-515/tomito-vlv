<script lang="ts">
  interface Props {
    /** Part of the phase that is left, from 0 to 1. */
    share: number;
    label: string;
    value: string;
  }
  const { share, label, value }: Props = $props();

  const RADIUS = 88;
  const LENGTH = 2 * Math.PI * RADIUS;
  const TICKS = Array.from({ length: 60 }, (_, index) => index);

  // Only a jump is animated: one second moves the ring less than a pixel, and animating it would
  // keep the screen busy all the time.
  let last = 1;
  const jump = $derived.by(() => {
    const far = Math.abs(share - last) > 0.02;
    last = share;
    return far;
  });
</script>

<progress max="1" value={1 - share} aria-label={label} aria-valuetext={value}></progress>
<svg viewBox="0 0 220 220" aria-hidden="true">
  {#each TICKS as tick (tick)}
    <line class={{ major: tick % 5 === 0, on: tick / 60 < share }} x1="110" x2="110" y1={tick % 5 === 0 ? 3 : 5} y2="9" transform="rotate({tick * 6} 110 110)" />
  {/each}
  <circle cx="110" cy="110" r={RADIUS} />
  <circle class={['left', { jump, empty: share <= 0 }]} cx="110" cy="110" r={RADIUS} stroke-dasharray={LENGTH} stroke-dashoffset={LENGTH * (1 - share)} transform="rotate(-90 110 110)" />
</svg>

<style>
  /* Read aloud, while the drawing is what the eyes see. */
  progress { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  svg { width: min(86cqw, 94cqh); aspect-ratio: 1; }
  line { stroke: var(--line); stroke-width: 1.2; stroke-linecap: round; }
  .major { stroke-width: 1.8; }
  .on { stroke: color-mix(in srgb, var(--phase) 60%, var(--line)); }
  circle { fill: none; stroke: var(--raised); stroke-width: 11; }
  .left { stroke: var(--phase); stroke-linecap: round; }
  .empty { stroke: none; }
  @media (prefers-reduced-motion: no-preference) {
    .jump { transition: stroke-dashoffset 0.45s cubic-bezier(0.3, 0, 0.1, 1); }
  }
</style>
