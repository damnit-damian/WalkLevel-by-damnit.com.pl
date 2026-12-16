<script lang="ts">
  // Settings > Help and diagnostics: report a problem, the log, recording, updates and
  // information about the app (docs/texts.md 18). "Report a problem…" is a plain button (no accent).
  import Card from '../../lib/ui/card.svelte';
  import Button from '../../lib/ui/button.svelte';
  import Switch from '../../lib/ui/switch.svelte';
  import WrapRow from './wrap-row.svelte';
  import { t } from '../../lib/texts';
  import { core, go, attempt, succeeded } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { LinkKind } from '../../lib/contract';

  const LINKS: [LinkKind, 'app.link.website' | 'app.link.privacy' | 'app.link.code'][] = [
    ['website', 'app.link.website'],
    ['privacy', 'app.link.privacy'],
    ['source', 'app.link.code'],
  ];
  const updateStatus = $derived(
    core.update.status ||
      (core.update.available ? t('update.available', { new_version: core.update.available }) : ''),
  );
</script>

<Card title={t('settings.help.title')}>
  <Button wide icon="report" text={t('settings.help.report')} onclick={() => go('report')} />
  <Switch
    title={t('settings.help.bt-logs')}
    description={t('settings.help.bt-logs-about')}
    checked={core.settings.detailedLogs}
    onchange={(v) => succeeded(api.settingsSet('detailedLogs', v))}
  />
  <Switch
    title={t('settings.help.recording')}
    description={t('settings.help.recording-about')}
    checked={core.settings.record}
    onchange={(v) => succeeded(api.settingsSet('record', v))}
  />
  <WrapRow>
    <Button text={t('settings.help.log')} onclick={() => go('log')} />
    <Button text={t('settings.help.logs-folder')} onclick={() => attempt(api.openFolder('logs'))} />
  </WrapRow>
</Card>

<Card title={t('settings.help.updates-title')}>
  {#if updateStatus}<p class="description" aria-live="polite">{updateStatus}</p>{/if}
  <Button
    wide
    text={t('settings.help.check')}
    disabled={core.update.busy || !core.app.installed}
    title={core.app.installed ? undefined : t('main.bar.update-unavailable')}
    onclick={() => attempt(api.updateCheck(false))}
  />
  <p class="about-app">{t('app.about-app', { version: core.app.version, author: core.statics.author })}</p>
  <p class="about-app">{t('settings.help.credits')}</p>
  <div class="links">
    {#each LINKS as [kind, key] (kind)}
      <Button variant="link" text={t(key)} onclick={() => attempt(api.openLink(kind))} />
    {/each}
  </div>
</Card>

<style>
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .about-app { font-size: var(--fs-sm); color: var(--text-2); overflow-wrap: anywhere; }
  .links { display: flex; flex-wrap: wrap; column-gap: var(--sp-5); min-width: 0; margin-block: -8px -6px; }
</style>
