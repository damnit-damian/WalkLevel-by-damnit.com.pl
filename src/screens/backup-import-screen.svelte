<script lang="ts">
  // Screen: Data backup, loading (route 'import'), docs/texts.md 17.2, contract 6.10.
  // Stages: choosing the file (the system dialog opens by itself on entry) -> preview (people, what
  // to load, people who already exist: merge / add as new, keeping my settings) -> result.
  // While choosing and after loading: restoring the data from before the last load (two clicks).
  // Accent: only the main action of the stage ("Choose backup file…", "Load", "Done").
  import { tick, untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import Icon from '../lib/ui/icon.svelte';
  import StatTile from '../lib/ui/stat-tile.svelte';
  import TileGrid from '../lib/ui/tile-grid.svelte';
  import CheckboxRow from './backup/checkbox-row.svelte';
  import Avatar from './backup/avatar.svelte';
  import * as api from '../lib/api';
  import { t, tl } from '../lib/texts';
  import { num } from '../lib/format';
  import { core, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import type { ImportChoice, ImportPreview, ImportReport } from '../lib/contract';

  let { active }: ScreenProps = $props();

  type Stage = 'choose' | 'preview' | 'result';
  type Mode = 'merge' | 'new';

  let stage = $state<Stage>('choose');
  let preview = $state<ImportPreview | null>(null);
  let report = $state<ImportReport | null>(null);
  let chosenPeople = $state<string[]>([]);
  let asNew = $state<string[]>([]);
  let settings = $state(true);
  let results = $state(true);
  let keepMine = $state(false);
  let opening = $state(false);
  let loading = $state(false);
  let restoring = $state(false);
  let stageEl = $state<HTMLElement>();

  // The button that had focus disappears with the stage change: keyboard focus goes to the first
  // action of the new stage instead of the start of the document.
  async function focusStage() {
    await tick();
    if (document.activeElement === document.body) stageEl?.querySelector<HTMLElement>('button:not(:disabled)')?.focus();
  }

  // focus=false when the dialog opens by itself on entry (nothing on this screen had focus)
  async function open(focus = true) {
    if (opening) return;
    opening = true;
    const p = await attempt(api.backupImportOpen());
    opening = false;
    if (!p) return; // dialog closed without a choice or a bad file (the message is already shown): keep what was there
    preview = p;
    chosenPeople = p.people.map((o) => o.id);
    asNew = [];
    settings = p.hasSettings;
    results = p.hasResults;
    keepMine = false;
    report = null;
    stage = 'preview';
    if (focus) void focusStage();
  }

  // Every entry to the screen: from the start, with the file dialog right away ("Load backup…").
  let wasActive = false;
  $effect(() => {
    const now = active;
    untrack(() => {
      if (now && !wasActive) {
        stage = 'choose';
        preview = null;
        report = null;
        void open(false);
      }
    });
    wasActive = now;
  });

  const fileDescription = $derived(
    preview
      ? t('backup.import.file-about', {
          version: preview.appVersion,
          count: preview.people.length,
          profiles: preview.people.reduce((s, o) => s + o.profiles, 0),
          sessions: preview.people.reduce((s, o) => s + o.sessions, 0),
        })
      : '',
  );
  const existing = $derived(preview?.people.filter((o) => o.exists) ?? []);
  const merged = $derived(existing.filter((o) => chosenPeople.includes(o.id) && !asNew.includes(o.id)));
  // card title on one line; the people's names are in the rows under the description
  const conflictTitle = $derived(t(existing.length === 1 ? 'backup.import.person-exists-title' : 'backup.import.people-exist'));
  const noPerson = $derived(chosenPeople.length === 0);

  function togglePerson(id: string, on: boolean) {
    chosenPeople = on ? [...chosenPeople.filter((x) => x !== id), id] : chosenPeople.filter((x) => x !== id);
  }
  function setMode(id: string, mode: Mode) {
    asNew = mode === 'new' ? [...asNew.filter((x) => x !== id), id] : asNew.filter((x) => x !== id);
  }

  async function load() {
    if (!preview || noPerson || loading) return;
    const choice: ImportChoice = {
      people: [...chosenPeople],
      settings: preview.hasSettings && settings,
      results: preview.hasResults && results,
      newPerson: asNew.filter((id) => chosenPeople.includes(id)),
      keepMySettings: settings && keepMine && merged.length > 0,
    };
    loading = true;
    const r = await attempt(api.backupImportApply(choice));
    loading = false;
    if (!r) return;
    report = r;
    stage = 'result';
    void focusStage();
  }

  async function restore() {
    if (restoring) return;
    restoring = true;
    const ok = await attempt(api.backupRestoreLatest().then(() => true));
    restoring = false;
    if (ok) back();
  }

  const [settingsTitle, settingsDescription] = tl('backup.import.settings');
  const [resultsTitle, resultsDescription] = tl('backup.import.results');
  const [keepTitle, keepDescription] = tl('backup.import.keep');
  const modes: { value: Mode; label: string }[] = [
    { value: 'merge', label: t('backup.import.merge') },
    { value: 'new', label: t('backup.import.as-new') },
  ];
</script>

<Page title={t('backup.import.title')}>
  <div class="stage" bind:this={stageEl}>
    {#if stage === 'choose'}
      <Card title={t('backup.import.file')}>
        <p class="description">{t('backup.import.choose-about')}</p>
        <div class="end">
          <span class="action">
            <Button variant="primary" wide text={t('backup.import.choose')} disabled={opening} onclick={() => open()} />
          </span>
        </div>
      </Card>
    {:else if stage === 'preview' && preview}
      <Card title={t('backup.import.file')}>
        <div class="file">
          <span class="file-glyph"><Icon name="file" size={20} /></span>
          <span class="file-text">
            <span class="file-name one-line wrap-anywhere" title={preview.file}>{preview.file}</span>
            <span class="description">{fileDescription}</span>
          </span>
          <span class="other">
            <Button text={t('backup.import.other-file')} disabled={opening || loading} onclick={() => open()} />
          </span>
        </div>
      </Card>

      <Card title={t('backup.import.what')}>
        <div class="list">
          {#each preview.people as o (o.id)}
            <CheckboxRow
              checked={chosenPeople.includes(o.id) ? 'yes' : 'no'}
              title={o.name}
              description={t('backup.import.person-about', {
                state: t(o.exists ? 'backup.import.person-exists' : 'backup.import.person-new'),
                profiles: o.profiles,
                sessions: o.sessions,
              })}
              onchange={(w) => togglePerson(o.id, w)}
            >
              {#snippet start()}<Avatar name={o.name} color={o.color} />{/snippet}
            </CheckboxRow>
          {/each}
          {#if preview.hasSettings || preview.hasResults}
            <div class="divider" role="presentation"></div>
          {/if}
          {#if preview.hasSettings}
            <CheckboxRow checked={settings ? 'yes' : 'no'} title={settingsTitle} description={settingsDescription} onchange={(w) => (settings = w)} />
          {/if}
          {#if preview.hasResults}
            <CheckboxRow checked={results ? 'yes' : 'no'} title={resultsTitle} description={resultsDescription} onchange={(w) => (results = w)} />
          {/if}
        </div>
      </Card>

      {#if existing.length > 0}
        <Card title={conflictTitle}>
          <p class="description">{t('backup.import.merge-about')}</p>
          <p class="description">{t('backup.import.as-new-about')}</p>
          {#each existing as o (o.id)}
            {@const chosen = chosenPeople.includes(o.id)}
            <div class="conflict" class:skipped={!chosen}>
              <span class="who">
                <Avatar name={o.name} color={o.color} size={28} />
                <span class="name one-line wrap-anywhere" title={o.name}>{o.name}</span>
              </span>
              <span class="mode">
                <SegmentedControl
                  options={modes}
                  value={asNew.includes(o.id) ? 'new' : 'merge'}
                  label={t('backup.import.conflict-aria', { person: o.name })}
                  disabled={!chosen}
                  onchange={(w) => setMode(o.id, w)}
                />
              </span>
            </div>
          {/each}
          {#if preview.hasSettings}
            <div class="divider" role="presentation"></div>
            <Switch
              bind:checked={keepMine}
              title={keepTitle}
              description={keepDescription}
              disabled={!settings || merged.length === 0}
            />
          {/if}
        </Card>
      {/if}

      <div class="footer">
        <p class="summary" class:error={noPerson} aria-live="polite">
          {noPerson ? t('backup.error.no-person') : t('backup.import.backup-before')}
        </p>
        <span class="action">
          <Button variant="primary" wide text={t('backup.import.load')} disabled={noPerson || loading || opening} onclick={load} />
        </span>
      </div>
    {:else if stage === 'result' && report}
      <Card title={t('backup.import.result.title')}>
        <TileGrid>
          <StatTile title={t('backup.import.result.new-people')} value={num(report.peopleAdded)} />
          <StatTile title={t('backup.import.result.merged')} value={num(report.peopleMerged)} />
          <StatTile title={t('backup.import.result.new-profiles')} value={num(report.profilesAdded)} />
          <StatTile title={t('backup.import.result.new-sessions')} value={num(report.sessionsAdded)} />
        </TileGrid>
        <div class="end">
          <span class="action">
            <Button variant="primary" wide text={t('backup.import.finish')} onclick={back} />
          </span>
        </div>
      </Card>
    {/if}
  </div>

  {#if stage !== 'preview' && core.app?.latestBackup}
    <Card title={t('backup.import.before.title')}>
      <p class="description">{t('backup.import.before.about')}</p>
      <div class="end">
        <span class="action">
          <Button variant="confirm" wide text={t('backup.import.before.restore')} disabled={restoring} onclick={restore} />
        </span>
      </div>
    </Card>
  {/if}
</Page>

<style>
  /* only for finding the stage's actions: the cards stay in the page column */
  .stage { display: contents; }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }

  .file {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  .file-glyph {
    display: grid;
    place-items: center;
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text-2);
  }
  .file-text { display: flex; flex-direction: column; flex: 1 1 200px; min-width: 0; }
  .other { display: flex; margin-inline-start: auto; }
  .file-name { font-weight: var(--fw-semibold); line-height: var(--lh-tight); }

  /* rows with boxes have their own inner padding: aligned with the edge of the card title */
  .list { display: flex; flex-direction: column; margin-inline: calc(-1 * var(--sp-2)); }
  .divider { height: 1px; margin-block: var(--sp-1); background: var(--line); }
  .list .divider { margin-inline: var(--sp-2); }
  .description + .conflict { margin-top: var(--sp-1); }

  .conflict {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  /* the person's name gets part of the free space (it does not shrink to a few letters next to
     the switch); in a narrow window the switch moves under the name at full width */
  .who { display: flex; align-items: center; gap: var(--sp-2); flex: 1 1 200px; min-width: 0; }
  .name { font-weight: var(--fw-semibold); }
  .skipped .who { color: var(--text-2); }
  .skipped .mode { opacity: 0.6; }
  .mode { flex: 1 1 300px; min-width: 0; }

  .footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-4);
  }
  /* the text takes the free space in the row; after wrapping the button has the full width */
  .summary { flex: 999 1 220px; min-width: 0; }
  .summary { font-size: var(--fs-sm); color: var(--text-2); }
  .summary.error { color: var(--text); font-weight: var(--fw-semibold); font-size: var(--fs-md); }
  .action { display: flex; flex: 1 0 auto; min-width: 0; }

  /* the button alone: on the right, full width in a narrow card */
  .end { container-type: inline-size; min-width: 0; }
  .end .action { width: max-content; max-width: 100%; margin-inline-start: auto; }
  @container (max-width: 439px) {
    .end .action { width: 100%; }
  }
</style>
