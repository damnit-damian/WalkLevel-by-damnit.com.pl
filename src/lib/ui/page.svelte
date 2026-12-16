<script lang="ts">
  // Screen layout (docs/design.md 6.3, 7.1, 9.1): a fixed title bar and its own scroll container
  // with a content column of at most 680 px. Every screen in src/screens/ starts with <Page>.
  import type { Snippet } from 'svelte';
  import PageHeader from './page-header.svelte';
  import { back } from '../state.svelte';

  interface Props {
    title: string;
    subtitle?: string;
    /** Main screen: no Back button, the title is never shortened. */
    home?: boolean;
    actions?: Snippet;
    children?: Snippet;
  }
  let { title, subtitle, home = false, actions, children }: Props = $props();
</script>

<div class="page">
  <div class="top">
    <div class="column">
      <PageHeader {title} {subtitle} {actions} fullTitle={home} onback={home ? undefined : back} />
    </div>
  </div>
  <div class="page-scroll">
    <div class="column content">
      {@render children?.()}
    </div>
  </div>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100%;
    min-width: 0;
  }
  /* the same room for the scrollbar as below keeps the title bar aligned with the content */
  .top { padding-inline-end: var(--scrollbar-w); min-width: 0; }
  .column {
    width: min(100%, var(--content-max));
    min-width: 0;
    margin-inline: auto;
  }
  .page-scroll {
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    overscroll-behavior: contain;
  }
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: 4px var(--sp-4) var(--sp-5);
  }
</style>
