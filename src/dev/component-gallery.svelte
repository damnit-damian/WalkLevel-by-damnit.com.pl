<script lang="ts">
  // Component gallery (route 'gallery', preview only: /?screen=gallery). Every component from
  // src/lib/ui with its longest texts; the "nothing sticks out" test checks them at
  // 420/740/1400 px. Texts come from the dictionary (docs/texts.md); this is not an app screen.
  import Page from '../lib/ui/page.svelte';
  import Button from '../lib/ui/button.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import Card from '../lib/ui/card.svelte';
  import AccordionHeader from '../lib/ui/accordion-header.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import StatTile from '../lib/ui/stat-tile.svelte';
  import TileGrid from '../lib/ui/tile-grid.svelte';
  import RarityBadge, { levelRarity } from '../lib/ui/rarity-badge.svelte';
  import XpBar from '../lib/ui/xp-bar.svelte';
  import ListRow from '../lib/ui/list-row.svelte';
  import Icon, { ICONS, type IconName } from '../lib/ui/icon.svelte';
  import { GLYPH_NAMES } from '../lib/ui/badge-glyphs';
  import { rarityName, t, splitTitle } from '../lib/texts';
  import { num, withUnit } from '../lib/format';
  import { showToast, core, type ScreenProps } from '../lib/state.svelte';
  import type { Rarity, ThemeChoice, HistoryRange, RankingScope } from '../lib/contract';

  let _props: ScreenProps = $props();

  const RARITIES: Rarity[] = ['pospolite', 'rzadkie', 'epickie', 'heroiczne', 'legendarne'];
  const STATUSES = ['none', 'scanning', 'connected', 'retrying', 'simulator'] as const;
  const statusLabels = [
    t('main.status.none.action'), t('main.status.scanning.action'), t('main.status.connected.action'),
    t('main.status.retrying.action'), t('main.status.simulator.action'),
  ];
  let status = $state(0);
  let checked = $state(true);
  let theme = $state<ThemeChoice>('system');
  let range = $state<HistoryRange>('week');
  let ranking = $state<RankingScope>('tydzien');
  let whose = $state('me');
  let open = $state([true, false, false]);
  let reportText = $state('Za');
  let password = $state('');
  const level = $derived(core.levels?.level ?? 12);
  const profile = $derived(splitTitle(t('settings.profiles.title', { osoba: core.people.people[0]?.name ?? '' })));
</script>

<Page title="Wzornik" subtitle={t('app.tagline')}>
  <Card title={profile.title} subtitle={profile.subtitle}>
    <div class="row">
      <Button variant="primary" text={t('report.send')} />
      <Button text={t('settings.data.export')} />
      <Button variant="stop" text={t('main.training.stop')} />
      <Button variant="confirm" text={t('session.remove.button')} onclick={() => showToast(t('session.removed'))} />
      <Button variant="link" text={t('app.link.privacy')} />
      <Button disabled text={t('common.cancel')} />
      <Button icon="add" text={t('settings.people.add-with-account')} />
    </div>
    <div class="row">
      <Button texts={statusLabels} text={statusLabels[status]} onclick={() => (status = (status + 1) % STATUSES.length)} />
      <Button variant="icon" icon="settings" label={t('main.bar.settings')} />
      <Button variant="icon" icon="chart" label={t('main.bar.history')} />
    </div>
  </Card>

  <Card>
    <Switch bind:checked title={t('settings.appearance.button')} description={t('settings.appearance.button-about')} />
    <Switch checked={false} title={t('settings.help.bt-logs')} description={t('settings.help.bt-logs-about')} />
    <Switch checked disabled title={t('settings.appearance.large-text')} description={t('settings.appearance.large-text-about')} />
  </Card>

  <Card title={t('settings.appearance.theme')}>
    <SegmentedControl
      label={t('settings.appearance.theme')}
      bind:value={theme}
      options={[
        { value: 'system', label: t('settings.appearance.theme.system') },
        { value: 'light', label: t('settings.appearance.theme.light') },
        { value: 'dark', label: t('settings.appearance.theme.dark') },
      ]}
    />
    <SegmentedControl
      label={t('history.range')}
      bind:value={range}
      options={[
        { value: 'day', label: t('history.range.today') },
        { value: 'week', label: t('history.range.7') },
        { value: 'month', label: t('history.range.30') },
        { value: 'all', label: t('history.range.all') },
      ]}
    />
    <SegmentedControl
      label={t('ranking.range')}
      bind:value={ranking}
      options={[
        { value: 'tydzien', label: t('ranking.range.week'), active: true },
        { value: 'miesiac', label: t('ranking.range.month') },
        { value: 'razem', label: t('ranking.range.all-time') },
        { value: 'poziom', label: t('ranking.range.levels') },
      ]}
    />
    <SegmentedControl
      label={t('history.whose')}
      bind:value={whose}
      options={[
        { value: 'me', label: t('history.whose.mine') },
        { value: 'all', label: t('history.whose.everyone') },
      ]}
    />
  </Card>

  <div class="accordions">
    <AccordionHeader icon="account" title={t('settings.category.people.name')} description={t('settings.category.people.about')} value={t('settings.value.people', { osoba: 'Damianejro_bardzo_dlugi1', pseudonim: 'Damianejro_bardzo_dlugi1' })} bind:open={open[0]}>
      <Card>
        <Switch checked title={t('settings.appearance.on-top')} description={t('settings.appearance.on-top-about')} />
      </Card>
    </AccordionHeader>
    <AccordionHeader icon="pad" title={t('settings.category.control.name')} description={t('settings.category.control.about')} value={t('settings.value.control', { profil: 'Gra o bardzo długiej nazwie, czterdzieści', tryb: t('mode.training.name'), klawisz_wlaczania: 'Ctrl+Shift+F8' })} bind:open={open[1]}>
      <Card>
        <TextField label={t('report.about-label')} placeholder={t('report.about-example')} type="multiline" bind:value={reportText} error={reportText.trim().length < 5 ? t('report.error.too-short', { liczba: 5 - reportText.trim().length }) : ''} />
      </Card>
    </AccordionHeader>
    <AccordionHeader icon="treadmill" title={t('settings.category.treadmill.name')} description={t('settings.category.treadmill.about')} value="WalkingPad X21 (KS-ST-X21C)" bind:open={open[2]} />
  </div>

  <Card>
    <TextField label={t('account.field.email')} placeholder="imie@poczta.pl" type="email" error={t('account.error.email')} />
    <TextField label={t('account.field.password')} type="password" bind:value={password} showLabel={t('account.field.password')} description={t('account.password-rules', { liczba: 10 })} />
    <TextField ariaLabel={t('friends.add-field')} placeholder={t('friends.add-field')} />
  </Card>

  <TileGrid>
    <StatTile title={t('main.counter.steps')} value={num(123456)} />
    <StatTile title="Kroki/min" label={t('main.counter.cadence')} value={null} />
    <StatTile title={t('main.counter.distance')} value={withUnit(1234.56, 'km', 2)} />
    <StatTile title={t('main.counter.time')} value="12 h 05 min" />
  </TileGrid>

  <Card title={t('leveling.rank-row', { poziom: level, ranga: core.levels?.rank.name ?? '' })} subtitle={t('leveling.xp', { xp: core.levels?.xp ?? 0, xp_max: core.levels?.levelCeilingXp ?? 0 })}>
    <div class="badges">
      <RarityBadge rarity={levelRarity(level)} number={level} size={62} label={t('leveling.rank-aria', { poziom: level, ranga: core.levels?.rank.name ?? '' })} />
      <RarityBadge rarity="legendarne" number={100} size={62} />
      {#each RARITIES as r, i (r)}
        <RarityBadge rarity={r} mark="korona" size={44} label={rarityName(r)} />
        <RarityBadge rarity={r} mark="stopy" size={44} locked progress={(i + 1) / 6} />
      {/each}
    </div>
    <XpBar value={core.levels?.levelFraction ?? 0.62} label={t('leveling.xp', { xp: core.levels?.xp ?? 0, xp_max: core.levels?.levelCeilingXp ?? 0 })} />
    <XpBar value={0.4} height={8} segments={0} color="var(--rarity-epickie)" label={t('leveling.progress.km', { liczba: '12,3', razem: 42 })} />
    <p class="hud" style:color="var(--rarity-epickie-text)">{t('rarity.epic')}</p>
  </Card>

  <Card>
    <div class="glyphs">
      {#each GLYPH_NAMES as glyph (glyph)}
        <RarityBadge rarity={RARITIES[glyph.length % 5]} mark={glyph} size={44} label={glyph} />
      {/each}
    </div>
  </Card>

  <div class="list">
    <ListRow title="Damianejro_bardzo_dlugi1_bez_spacji" description={t('settings.people.row', { liczba: 6, kroki: 12345, pseudonim: 'Damianejro' })} icon="account" selected />
    <ListRow title="Gra o bardzo długiej nazwie, czterdzieści" description={t('history.sessions.row', { dzien: t('history.sessions.today'), godzina: '18:20', osoba: 'Damian', profil: 'Skyrim', kroki: 5432, czas: '42 min', kmh: '3,1' })} glyph={''} onclick={() => showToast(t('common.unknown-error'), 'error')} />
    <ListRow title={t('backup.import.conflict', { osoba: 'Damian' })} description={t('backup.import.merge-about')}>
      {#snippet end()}
        <Switch label={t('backup.import.merge')} checked />
      {/snippet}
    </ListRow>
  </div>

  <Card>
    <div class="icons">
      {#each Object.keys(ICONS) as name (name)}
        <span title={name}><Icon name={name as IconName} size={20} /></span>
      {/each}
    </div>
    <Button text={t('app.save.saved')} onclick={() => showToast(t('backup.import.backup-before'))} />
  </Card>
</Page>

<style>
  .row { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .row > :global(*) { flex: 1 1 160px; }
  .accordions, .list { display: flex; flex-direction: column; gap: var(--sp-2); }
  .badges, .glyphs, .icons { display: flex; flex-wrap: wrap; gap: var(--sp-2); align-items: center; }
  .icons { gap: var(--sp-3); color: var(--text-2); }
</style>
