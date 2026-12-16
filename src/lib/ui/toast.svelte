<script lang="ts">
  // Toast at the bottom of the window (docs/design.md 8.12): --ink, 4 s (timed in state.svelte.ts),
  // a click hides it, a new one replaces the old. Enter opacity + translateY 220 ms, leave 180 ms.
  import { fade } from 'svelte/transition';
  import type { Toast } from '../contract';

  interface Props {
    toast: (Toast & { id: number }) | null;
    onclose: () => void;
  }
  let { toast, onclose }: Props = $props();
</script>

<div class="layer" role="status" aria-live="polite">
  {#if toast}
    {#key toast.id}
      <button type="button" class="toast" class:error={toast.kind === 'error'} onclick={onclose} out:fade={{ duration: 100 }}>
        {toast.text}
      </button>
    {/key}
  {/if}
</div>

<style>
  .layer {
    position: fixed;
    /* in the screen column, next to the friends panel (App.svelte sets --panel-left/-right) */
    left: var(--panel-left, 0px);
    right: var(--panel-right, 0px);
    bottom: 20px;
    z-index: 20;
    display: grid;
    justify-items: center;
    padding: 0 var(--sp-4);
    pointer-events: none;
  }
  .layer > :global(*) { grid-area: 1 / 1; }
  .toast {
    width: min(420px, 100%, calc(var(--content-max) - 32px));
    padding: 10px 14px;
    border-radius: var(--r-md);
    background: var(--ink);
    color: var(--on-ink);
    box-shadow: var(--shadow-pop);
    font-size: 0.9375rem;
    font-weight: var(--fw-semibold);
    line-height: var(--lh-body);
    text-align: center;
    overflow-wrap: anywhere;
    pointer-events: auto;
    animation: wl-rise var(--t-in) var(--ease-enter);
  }
  .error { outline: 2px solid var(--danger); outline-offset: -2px; }
</style>
