<script lang="ts">
  // Update banner (docs/design.md 9.2): the first card of the main screen when a newer version is
  // out. The same card shows the download progress and, after a failure, its reason.
  import Button from '../../lib/ui/button.svelte';
  import Icon from '../../lib/ui/icon.svelte';
  import { t } from '../../lib/texts';
  import { core, attempt } from '../../lib/state.svelte';
  import * as api from '../../lib/api';

  const update = $derived(core.update);
  const working = $derived(update.busy || update.installing);
  const title = $derived(working ? t('main.update.working') : t('main.update.title'));
  const subtitle = $derived(
    update.status || (update.available ? t('main.update.about', { new_version: update.available }) : ''),
  );
</script>

<section class="container"><div class="banner">
  <span class="icon"><Icon name="download" /></span>
  <span class="texts">
    <span class="title" role="status">{title}</span>
    <span class="subtitle">{subtitle}</span>
  </span>
  <!-- at most one primary button per screen: the status card goes first -->
  <Button
    variant={core.device.status.primary ? 'plain' : 'primary'}
    text={t('main.update.action')}
    disabled={working}
    onclick={() => attempt(api.updateCheck(true))}
  />
</div></section>

<style>
  .container {
    container-type: inline-size;
    min-width: 0;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--surface-2);
    contain: layout paint;
  }
  .banner {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    min-height: 60px;
    padding: 8px 8px 8px 14px;
  }
  /* narrow: the button under the texts, as in the status card */
  @container (max-width: 459px) {
    .banner {
      grid-template-columns: auto minmax(0, 1fr);
      row-gap: 8px;
      padding: 10px 12px 12px;
    }
    .banner > :global(.button) { grid-column: 1 / -1; width: 100%; }
  }
  .icon { display: flex; }
  .texts { display: flex; flex-direction: column; min-width: 0; overflow-wrap: anywhere; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .subtitle { font-size: var(--fs-md); color: var(--text-2); line-height: var(--lh-tight); }
</style>
