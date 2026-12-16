<script lang="ts">
  // Save status under a form that saves itself: "Changes save automatically", and after every save
  // "Saved" for 2 s. One line with a fixed height.
  import Icon from '../../lib/ui/icon.svelte';
  import { t } from '../../lib/texts';

  interface Props {
    /** Grows with every successful save. */
    count: number;
  }
  let { count }: Props = $props();
  let saved = $state(false);

  $effect(() => {
    if (count === 0) return;
    saved = true;
    const timer = setTimeout(() => (saved = false), 2000);
    return () => clearTimeout(timer);
  });
</script>

<p class="save" role="status">
  <span class="one-line">{saved ? t('app.save.saved') : t('app.save.auto')}</span>
  <span class="mark" class:visible={saved}><Icon name="check" size={12} /></span>
</p>

<style>
  .save {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding-inline: 15px;      /* aligned with the card text (border 1 + padding 14) */
    font-size: var(--fs-sm);
    line-height: var(--lh-body);
    color: var(--text-2);
  }
  .mark { opacity: 0; transition: opacity var(--t-color) linear; }
  .visible { opacity: 1; }
</style>
