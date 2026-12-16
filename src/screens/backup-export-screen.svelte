<script lang="ts">
  // Screen: Data backup, saving (route 'export'), docs/texts.md 17.1, contract 6.10.
  // Choice of people and profiles (a person's box is "partial" when only some profiles are checked),
  // what to save, the results range, a summary the core counts live, and saving the file (system dialog).
  // Accent: only the "Save backup file…" button.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import CheckboxRow, { type CheckState } from './backup/checkbox-row.svelte';
  import Avatar from './backup/avatar.svelte';
  import ProfileIcon from './backup/profile-icon.svelte';
  import * as api from '../lib/api';
  import { t, tl } from '../lib/texts';
  import { core, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import type { ExportChoice, ExportRange, ExportSummary, Person } from '../lib/contract';

  let { active }: ScreenProps = $props();

  let chosen = $state<Record<string, string[]>>({});
  let settings = $state(true);
  let results = $state(true);
  let logs = $state(false);
  let range = $state<ExportRange>('all');
  let summary = $state<ExportSummary | null>(null);
  let saving = $state(false);

  const people = $derived(core.people?.people ?? []);

  // Every entry to the screen starts with everything chosen (as in 0.5.x).
  let wasActive = false;
  $effect(() => {
    const now = active;
    untrack(() => {
      if (now && !wasActive) {
        chosen = Object.fromEntries(people.map((o) => [o.id, o.profiles.map((p) => p.id)]));
        settings = true;
        results = true;
        logs = false;
        range = 'all';
      }
    });
    wasActive = now;
  });

  const choice = $derived<ExportChoice>({
    people: Object.fromEntries(
      people.map((o) => [o.id, o.profiles.map((p) => p.id).filter((id) => chosen[o.id]?.includes(id))]),
    ),
    settings,
    results,
    logs,
    range,
  });
  const peopleCount = $derived(Object.values(choice.people).filter((l) => l.length > 0).length);
  const error = $derived(
    peopleCount === 0 ? t('backup.error.no-person') : !(settings || results || logs) ? t('backup.error.no-content') : null,
  );

  // Summary from the core on every change of the choice; an older reply does not overwrite a newer one.
  let requestNo = 0;
  $effect(() => {
    if (!active || error) return;
    const c = $state.snapshot(choice);
    const n = ++requestNo;
    api.backupExportSummary(c).then(
      (s) => { if (n === requestNo) summary = s; },
      () => { if (n === requestNo) summary = null; },
    );
  });

  const footerText = $derived(
    error ??
      (summary
        ? t('backup.export.summary', { count: summary.people, profiles: summary.profiles, sessions: summary.sessions })
        : ''),
  );

  function personState(o: Person): CheckState {
    const count = choice.people[o.id]?.length ?? 0;
    return count === 0 ? 'no' : count === o.profiles.length ? 'yes' : 'partial';
  }
  function togglePerson(o: Person, on: boolean) {
    chosen[o.id] = on ? o.profiles.map((p) => p.id) : [];
  }
  function toggleProfile(o: Person, id: string, on: boolean) {
    const current = (chosen[o.id] ?? []).filter((x) => x !== id);
    chosen[o.id] = on ? [...current, id] : current;
  }

  async function save() {
    if (error || saving) return;
    saving = true;
    const result = await attempt(api.backupExport($state.snapshot(choice)));
    saving = false;
    if (result) back(); // null: the save dialog was closed without a choice, we stay
  }

  const [settingsTitle, settingsDescription] = tl('backup.export.settings');
  const [resultsTitle, resultsDescription] = tl('backup.export.results');
  const [logsTitle, logsDescription] = tl('backup.export.logs');
  const ranges: { value: ExportRange; label: string }[] = [
    { value: 'all', label: t('backup.export.range.all') },
    { value: 'year', label: t('backup.export.range.year') },
    { value: 'month', label: t('backup.export.range.30') },
  ];
</script>

<Page title={t('backup.export.title')}>
  <Card title={t('backup.export.people')}>
    <div class="list">
      {#each people as o (o.id)}
        <div class="person">
          <CheckboxRow
            checked={personState(o)}
            title={o.name}
            description={t('backup.export.selected-profiles', { count: choice.people[o.id]?.length ?? 0, total: o.profiles.length })}
            onchange={(w) => togglePerson(o, w)}
          >
            {#snippet start()}<Avatar name={o.name} color={o.color} />{/snippet}
          </CheckboxRow>
          {#each o.profiles as p (p.id)}
            <CheckboxRow
              indent
              checked={choice.people[o.id]?.includes(p.id) ? 'yes' : 'no'}
              title={p.name}
              onchange={(w) => toggleProfile(o, p.id, w)}
            >
              {#snippet start()}<ProfileIcon icon={p.icon} />{/snippet}
            </CheckboxRow>
          {/each}
        </div>
      {/each}
    </div>
  </Card>

  <Card title={t('backup.export.what')}>
    <div class="list">
      <CheckboxRow checked={settings ? 'yes' : 'no'} title={settingsTitle} description={settingsDescription} onchange={(w) => (settings = w)} />
      <CheckboxRow checked={results ? 'yes' : 'no'} title={resultsTitle} description={resultsDescription} onchange={(w) => (results = w)} />
      <CheckboxRow checked={logs ? 'yes' : 'no'} title={logsTitle} description={logsDescription} onchange={(w) => (logs = w)} />
    </div>
  </Card>

  <Card title={t('backup.export.range')}>
    <div class:disabled={!results}>
      <SegmentedControl options={ranges} bind:value={range} label={t('backup.export.range')} disabled={!results} />
    </div>
  </Card>

  <div class="footer">
    <p class="summary" class:error={!!error} aria-live="polite">{footerText}</p>
    <span class="action">
      <Button variant="primary" wide text={t('backup.export.save')} disabled={!!error || saving} onclick={save} />
    </span>
  </div>
  <p class="note">{t('backup.export.file-description')}</p>
</Page>

<style>
  /* rows with boxes have their own inner padding: aligned with the edge of the card title */
  .list { display: flex; flex-direction: column; margin-inline: calc(-1 * var(--sp-2)); }
  /* the range does not matter when results are not saved */
  .disabled { opacity: 0.6; }
  /* line between people aligned with the row content (as when loading a backup) */
  .person + .person::before {
    content: '';
    display: block;
    height: 1px;
    margin: var(--sp-1) var(--sp-2);
    background: var(--line);
  }

  .footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-4);
    margin-top: var(--sp-1);
  }
  /* the text takes the free space in the row; after wrapping the button has the full width */
  .summary {
    flex: 999 1 220px;
    min-width: 0;
    min-height: calc(var(--fs-md) * var(--lh-body));
    font-size: var(--fs-md);
    color: var(--text-2);
  }
  .summary.error { color: var(--text); font-weight: var(--fw-semibold); }
  .action { display: flex; flex: 1 0 auto; min-width: 0; }
  .note { font-size: var(--fs-sm); color: var(--text-2); }
</style>
