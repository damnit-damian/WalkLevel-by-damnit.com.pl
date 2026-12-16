<script lang="ts">
  // Stat tile grid (docs/design.md 7.3): 4 in a row from a 4 x 110 + 3 x 8 px container,
  // 2 x 2 when narrower (tile height unchanged).
  import type { Snippet } from 'svelte';
  let { children }: { children: Snippet } = $props();
</script>

<div class="container"><div class="grid">{@render children()}</div></div>

<style>
  .container { container-type: inline-size; min-width: 0; }
  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--sp-2); }
  @container (min-width: 464px) {
    .grid { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  }
</style>
