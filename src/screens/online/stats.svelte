<script lang="ts">
  // Stats on the right in two lines (docs/design.md 8.11, 9.4): "12 345" in the number font +
  // smaller "steps", below "12.3 km" (or another second line). Right-aligned, a number never wraps
  // in half.
  interface Props {
    value: string;
    unit: string;
    below?: string;
  }
  let { value, unit, below = '' }: Props = $props();
</script>

<span class="stats">
  <span class="top"><span class="value num">{value}</span> <span class="unit">{unit}</span></span>
  {#if below}<span class="below">{below}</span>{/if}
</span>

<style>
  .stats { display: flex; flex-direction: column; align-items: flex-end; min-width: 0; text-align: end; }
  .top { line-height: var(--lh-tight); }
  .value { font-size: var(--fs-base); white-space: nowrap; }
  .unit,
  .below { font-size: var(--fs-sm); color: var(--text-2); white-space: nowrap; }
  .below { line-height: var(--lh-tight); }
</style>
