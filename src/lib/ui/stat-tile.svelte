<script lang="ts">
  // Stat tile (docs/design.md 8.7): fixed height 64, the Bahnschrift value scales with the tile
  // width, ellipsis as a last resort. No data: "–".
  interface Props {
    title: string;
    value: string | null;
    /** Full name for screen readers (e.g. "Steps per minute" for the title "Steps/min"). */
    label?: string;
  }
  let { title, value, label }: Props = $props();
  const text = $derived(value ?? '–');
</script>

<div class="tile" role="group" aria-label={label ?? title}>
  <span class="title one-line" aria-hidden="true">{title}</span>
  <span class="value num one-line" title={text}>{text}</span>
</div>

<style>
  .tile {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
    min-width: 0;
    height: 64px;
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
    container-type: inline-size;
  }
  .title { font-size: var(--fs-xs); color: var(--text-2); line-height: var(--lh-tight); }
  .value {
    font-size: clamp(1.125rem, 9cqi, 1.5rem);
    line-height: 1.1;
    padding-block-start: 0.06em;
  }
</style>
