<script lang="ts">
  // Screen: Supported treadmills (route 'models'), docs/texts.md 14.1. The list of treadmill profiles
  // grouped by driver (KingSmith, FTMS), downloading new ones and adding from a file.
  // Data: core.models (api.modelsRefresh on every entry). Accent: "Check for new models".
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import { t } from '../lib/texts';
  import { num } from '../lib/format';
  import * as api from '../lib/api';
  import { core, attempt, type ScreenProps } from '../lib/state.svelte';
  import type { ModelItem } from '../lib/contract';

  let { active }: ScreenProps = $props();

  $effect(() => {
    if (active) void attempt(api.modelsRefresh());
  });

  interface Group {
    driver: string;
    name: string;
    models: ModelItem[];
  }

  // Drivers by name; within a driver the specific models come before whole-brand profiles
  const groups = $derived.by(() => {
    const byDriver = new Map<string, Group>();
    for (const m of core.models.items) {
      const g = byDriver.get(m.driver) ?? { driver: m.driver, name: m.driverName, models: [] };
      g.models.push(m);
      byDriver.set(m.driver, g);
    }
    const list = [...byDriver.values()].sort((a, b) => a.name.localeCompare(b.name, 'pl'));
    for (const g of list) g.models.sort((a, b) => Number(a.generic) - Number(b.generic) || a.name.localeCompare(b.name, 'pl'));
    return list;
  });

  const kmh = (x: number) => num(x, 1);

  // one file dialog and one download at a time (a double click started two)
  let addingFile = $state(false);
  let fetching = $state(false);
  async function fetchModels() {
    if (fetching) return;
    fetching = true;
    try {
      await attempt(api.modelsFetch());
    } finally {
      fetching = false;
    }
  }
  async function addFile() {
    if (addingFile) return;
    addingFile = true;
    try {
      await attempt(api.modelsAddFile());
    } finally {
      addingFile = false;
    }
  }

  function details(m: ModelItem): string {
    const parts: string[] = [];
    if (m.generic) parts.push(t('models.brand-others'));
    parts.push(t('models.range', { min_kmh: kmh(m.caps.speedMin), max_kmh: kmh(m.caps.speedMax) }));
    if (m.caps.startDelayS >= 1) parts.push(t('models.start-delay', { sekundy: Math.round(m.caps.startDelayS) }));
    if (m.match.length) parts.push(t('models.names', { lista: m.match.slice(0, 3).map((n) => `${n}…`).join(', ') }));
    parts.push(m.source === 'wbudowany' ? t('models.built-in') : t('models.extra'));
    return parts.join(' · ');
  }
</script>

<Page title={t('models.title')}>
  <p class="description">{t('models.about')}</p>

  <div class="actions">
    <span class="action">
      <Button text={t('models.add')} title={t('models.add-hint')} wide disabled={addingFile} onclick={addFile} />
    </span>
    <span class="action">
      <Button
        variant="primary"
        text={t('models.check')}
        wide
        disabled={core.models.busy || fetching}
        onclick={fetchModels}
      />
    </span>
  </div>
  {#if core.models.status}<p class="status" role="status">{core.models.status}</p>{/if}

  {#each groups as g (g.driver)}
    <Card title={g.name}>
      <ul class="list">
        {#each g.models as m (m.id)}
          <li class="model">
            <span class="text">
              <span class="name wrap-anywhere">{m.mine ? t('models.yours', { model: m.name }) : m.name}</span>
              <span class="details wrap-anywhere">{details(m)}</span>
            </span>
            {#if m.removable}
              <Button
                text={t('models.remove')}
                label={t('models.remove-aria', { model: m.name })}
                onclick={() => void attempt(api.modelsRemove(m.id))}
              />
            {/if}
          </li>
        {/each}
      </ul>
    </Card>
  {/each}
</Page>

<style>
  .description {
    font-size: var(--fs-md);
    color: var(--text-2);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
  /* basis = label width: both in one row when they fit, otherwise one under the other */
  .action { display: flex; flex: 1 1 auto; min-width: 0; }
  /* the message under the buttons only moves what is below; the clicked button stays in place */
  .status {
    margin-top: calc(var(--sp-1) * -1);
    font-size: var(--fs-sm);
    color: var(--text-2);
  }
  .list { display: flex; flex-direction: column; }
  .model {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    min-width: 0;
    padding-block: 10px;
  }
  .model + .model { border-top: 1px solid var(--line); }
  .model:last-child { padding-bottom: 0; }
  .text { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .name {
    font-size: var(--fs-base);
    font-weight: var(--fw-semibold);
    line-height: var(--lh-tight);
  }
  .details {
    font-size: var(--fs-sm);
    color: var(--text-2);
    line-height: var(--lh-body);
  }
</style>
