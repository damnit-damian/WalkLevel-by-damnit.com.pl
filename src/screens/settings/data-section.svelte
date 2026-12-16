<script lang="ts">
  // Settings > Data and backup (docs/texts.md 17).
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import WrapRow from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { core, go, attempt } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
</script>

<Card title={t('settings.data.title')}>
  <p class="description">{t('settings.data.about')}</p>
  <WrapRow>
    <Button text={t('settings.data.export')} onclick={() => go('export')} />
    <Button text={t('settings.data.import')} onclick={() => go('import')} />
  </WrapRow>
  {#if core.app.latestBackup}
    <Button
      wide
      variant="confirm"
      text={t('settings.data.restore')}
      onclick={() => attempt(api.backupRestoreLatest())}
    />
  {/if}
  <Button
    wide
    icon="folder-open"
    text={t('settings.data.folder')}
    title={t('settings.data.folder-hint')}
    onclick={() => attempt(api.openFolder('data'))}
  />
</Card>

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
