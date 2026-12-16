<script lang="ts">
  // Ustawienia > Dane i kopia (docs/texts.md 17).
  import Karta from '../../lib/ui/card.svelte';
  import Przycisk from '../../lib/ui/button.svelte';
  import Rzad from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { stan, idz, wykonaj } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
</script>

<Karta tytul={t('settings.data.title')}>
  <p class="opis">{t('settings.data.about')}</p>
  <Rzad>
    <Przycisk napis={t('settings.data.export')} onclick={() => idz('export')} />
    <Przycisk napis={t('settings.data.import')} onclick={() => idz('import')} />
  </Rzad>
  {#if stan.app.latestBackup}
    <Przycisk
      szeroki
      wariant="potwierdz"
      napis={t('settings.data.restore')}
      onclick={() => wykonaj(api.backupRestoreLatest())}
    />
  {/if}
  <Przycisk
    szeroki
    ikona="folder_otworz"
    napis={t('settings.data.folder')}
    title={t('settings.data.folder-hint')}
    onclick={() => wykonaj(api.openFolder('dane'))}
  />
</Karta>

<style>
  .opis { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
</style>
