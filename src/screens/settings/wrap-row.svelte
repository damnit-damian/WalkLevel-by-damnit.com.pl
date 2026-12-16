<script lang="ts">
  // A row of buttons that wraps (docs/design.md 7.2 point 2): children get `flex: 1 1 160px`, and
  // when the label of one of them does not fit they move below (instead of cutting the label).
  // A child with the `narrow` class keeps its own width.
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div class="row">{@render children()}</div>

<style>
  .row { display: flex; flex-wrap: wrap; gap: var(--sp-2); min-width: 0; }
  .row.row > :global(*) { flex: 1 1 160px; min-width: fit-content; }
  .row.row > :global(.narrow) { flex: 0 0 auto; }
</style>
