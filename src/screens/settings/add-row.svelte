<script lang="ts">
  // "Add…" (docs/design.md 8.14): height 50, dashed --control border, --text text.
  import Icon from '../../lib/ui/icon.svelte';

  interface Props {
    text: string;
    onclick: () => void;
  }
  let { text, onclick }: Props = $props();
</script>

<button type="button" class="add" {onclick}>
  <Icon name="add" />
  <span class="one-line">{text}</span>
</button>

<style>
  .add {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    width: 100%;
    min-width: 0;
    height: 50px;
    padding: 0 16px;
    border: 1px dashed var(--control);
    border-radius: var(--r-md);
    color: var(--text);
    font-weight: var(--fw-semibold);
    transition: background-color var(--t-color) linear;
  }
  .add:hover { background: var(--surface-2); }
</style>
