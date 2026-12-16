<script lang="ts">
  // Screen: Person wizard (route 'wizard'), docs/texts.md 19; behaves like the Wizard from
  // bieznia/gui/ekrany/osoba.py. Three steps: the person's name and color, the first game profile,
  // the control mode. Mode 'first' (first start, no Back) or 'add' (a new person).
  // On every entry the wizard starts over (api.wizardSeed). Accent: Next/Done.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Button from '../lib/ui/button.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import Icon, { type IconName } from '../lib/ui/icon.svelte';
  import OptionRow from './wizard/option-row.svelte';
  import ColorPalette from './wizard/color-palette.svelte';
  import { t, tl, type TextKey } from '../lib/texts';
  import { swatch } from '../lib/theme';
  import * as api from '../lib/api';
  import { go, core, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import type { ColorName, Direction, GamePick, WizardMode } from '../lib/contract';

  let { params, active }: ScreenProps = $props();

  const mode = $derived<WizardMode>(params.wizardMode ?? (core.people.ready ? 'add' : 'first'));
  const first = $derived(mode === 'first');
  const migration = $derived(first && core.app.legacy02);
  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId) ?? null);

  // ---------------- wizard state ----------------
  let step = $state<1 | 2 | 3>(1);
  let name = $state('');
  let initialName = '';
  let suggestions = $state<string[]>([]);
  let color = $state<ColorName>('Mięta');
  let game = $state<GamePick | null>(null);
  let gameName = $state('');
  let gameColor = $state<ColorName>('Mięta');
  let useGame = $state(false);
  let gamePalette = $state(false);
  let copyProfiles = $state(false);
  let direction = $state<Direction>('keyboard');
  let busy = $state(false);

  let progress: HTMLDivElement | undefined;

  /** A new step starts at the top (the progress bar and title stay visible in a low window too). */
  function goToStep(n: 1 | 2 | 3) {
    step = n;
    progress?.closest('.page-scroll')?.scrollTo({ top: 0 });
  }

  /** A fresh wizard on entering the screen (the screen is mounted once and then only hidden). */
  async function begin(m: WizardMode) {
    goToStep(1);
    game = null;
    gameName = '';
    useGame = false;
    gamePalette = false;
    copyProfiles = false;
    busy = false;
    // as in 0.5: when adding a person and after the update from 0.2 the current mode, otherwise Keys
    const d = core.settings.direction;
    const fromSettings = m === 'add' || core.app.legacy02;
    direction = fromSettings ? d : 'keyboard';
    const seed = await attempt(api.wizardSeed(m));
    if (!seed) return;
    name = initialName = seed.name;
    suggestions = seed.suggestions;
    color = seed.color;
  }

  /** A picked but unsaved game: its temporary icon has to be removed. */
  function dropGame() {
    if (game) void attempt(api.gamePickDiscard(game.pickId));
    game = null;
  }

  let wasActive = false;
  $effect(() => {
    const a = active;
    const m = mode;
    untrack(() => {
      if (a && !wasActive) void begin(m);
      if (!a && wasActive) dropGame();
      wasActive = a;
    });
  });

  // ---------------- step 1: name and color ----------------
  const initial = $derived((name.trim() || '?').charAt(0).toLocaleUpperCase('pl'));

  async function randomName() {
    const n = await attempt(api.nameRandom());
    if (n) name = n;
  }

  // ---------------- step 2: the first game profile ----------------
  async function pickGame() {
    const g = await attempt(api.gamePick('folder'));
    if (!g) return;
    if (game) void attempt(api.gamePickDiscard(game.pickId));
    game = g;
    gameName = g.name;
    gameColor = g.iconColor;
    useGame = true;
    gamePalette = false;
  }

  const profileName = $derived(useGame && game ? gameName.trim() || game.name : t('names.default-profile'));
  const [gameTitle, gameDescription] = $derived(tl('wizard.game.browse'));
  const [defaultTitle, defaultDescription] = $derived(tl(migration ? 'wizard.game.keep' : 'wizard.game.default'));

  // ---------------- step 3: control mode ----------------
  const MODES: Array<{ direction: Direction; icon: IconName; key: TextKey }> = [
    { direction: 'keyboard', icon: 'keyboard', key: 'wizard.mode.keys' },
    { direction: 'gamepad', icon: 'pad', key: 'wizard.mode.pad' },
    { direction: 'treadmill', icon: 'walk', key: 'wizard.mode.walking' },
    { direction: 'training', icon: 'training', key: 'wizard.mode.training' },
  ];

  // ---------------- navigation ----------------
  const title = $derived(
    step === 1
      ? t(migration ? 'wizard.name.title-migration' : 'wizard.name.title')
      : step === 2 ? t('wizard.game.title') : t('wizard.mode.title'),
  );

  function goBack() {
    if (step > 1) {
      goToStep(step === 3 ? 2 : 1);
      return;
    }
    dropGame();
    back();
  }

  async function next() {
    if (step === 1) {
      name = name.trim() || initialName || t('wizard.name.default');
      goToStep(2);
    } else if (step === 2) {
      goToStep(3);
    } else {
      await finish();
    }
  }

  async function finish() {
    if (busy) return;
    busy = true;
    const g = useGame && game ? { pickId: game.pickId, name: gameName.trim() || game.name, color: gameColor } : null;
    const ok = await attempt(
      api.wizardFinish({
        mode,
        name: name.trim() || t('wizard.name.default'),
        color,
        copyProfiles: mode === 'add' && copyProfiles,
        game: g,
        direction,
      }).then(() => true),
    );
    busy = false;
    if (!ok) return;
    game = null; // the icon belongs to the new profile now
    go('main');
  }
</script>

<Page {title} subtitle={t('wizard.step', { count: step })} home={first}>
  <div class="progress" aria-hidden="true" bind:this={progress}>
    {#each [1, 2, 3] as n (n)}<span class="segment" class:done={n <= step}></span>{/each}
  </div>

  {#if step === 1}
    <p class="description">{t(migration ? 'wizard.name.about-migration' : 'wizard.name.about')}</p>
    <div class="avatar" style:--swatch={swatch(color, core.statics.palette)} aria-hidden="true">{initial}</div>
    <div class="name">
      <TextField bind:value={name} ariaLabel={t('wizard.name.field')} maxlength={40} onenter={() => void next()} />
      <Button variant="icon" icon="shuffle" label={t('wizard.name.random')} onclick={() => void randomName()} />
    </div>
    {#if suggestions.length}
      <p class="small">{t('wizard.name.suggestions')}</p>
      <div class="suggestions">
        {#each suggestions as s (s)}
          <span class="suggestion"><Button text={s} wide onclick={() => (name = s)} /></span>
        {/each}
      </div>
    {/if}
    <h2 class="section">{t('wizard.name.color')}</h2>
    <ColorPalette palette={core.statics.palette} value={color} label={t('wizard.name.color')} onchange={(k) => (color = k)} />
  {:else if step === 2}
    <p class="description">{t('wizard.game.about')}</p>
    <div class="options" role="radiogroup" aria-label={t('wizard.game.title')}>
      <OptionRow
        icon="folder"
        title={gameTitle}
        description={gameDescription}
        selected={useGame && !!game}
        onclick={() => (game ? (useGame = true) : void pickGame())}
      >
        {#if game}
          <div class="game">
            <span class="file">
              <span class="game-icon" style:--swatch={swatch(gameColor, core.statics.palette)}>
                {#if game.icon.url}
                  <img src={game.icon.url} alt="" width="28" height="28" />
                {:else}
                  <Icon glyph={game.icon.glyph ?? core.statics.defaultGlyph} size={20} />
                {/if}
              </span>
              <span class="file-text">
                <span class="file-name one-line" title={game.exe}>{game.exeName}</span>
                <span class="small one-line" title={game.exe}>…\{game.folderName}</span>
              </span>
            </span>
            <span class="game-actions">
              <Button
                label={t('color.aria', { color: gameColor })}
                title={t('color.aria', { color: gameColor })}
                onclick={() => (gamePalette = !gamePalette)}
              >
                <span class="color-button"><span class="color-dot" style:--swatch={swatch(gameColor, core.statics.palette)}></span>{t('color.button')}</span>
              </Button>
              <Button text={t('wizard.game.change')} onclick={() => void pickGame()} />
            </span>
          </div>
          <TextField
            bind:value={gameName}
            ariaLabel={t('wizard.game.name-aria')}
            placeholder={t('wizard.game.name')}
            maxlength={core.statics.account.gameNameMax}
          />
          {#if gamePalette}
            <div class="expand">
              <ColorPalette
                palette={core.statics.palette}
                value={gameColor}
                label={t('color.button')}
                note={gameColor === game.iconColor ? t('color.from-icon') : t('color.manual', { color: game.iconColor })}
                onchange={(k) => (gameColor = k)}
              />
            </div>
          {:else if gameColor === game.iconColor}
            <p class="small">{t('wizard.game.color-from-icon', { color: gameColor })}</p>
          {/if}
        {/if}
      </OptionRow>
      <OptionRow icon="walk" title={defaultTitle} description={defaultDescription} selected={!(useGame && game)} onclick={() => (useGame = false)} />
    </div>
    {#if mode === 'add' && person}
      <div class="copy">
        <Switch
          title={t('wizard.game.copy-from', { person: person.name })}
          description={t('wizard.game.copy-about')}
          bind:checked={copyProfiles}
        />
      </div>
    {/if}
  {:else}
    <p class="description">{t('wizard.mode.about', { profile: profileName })}</p>
    <div class="options" role="radiogroup" aria-label={t('wizard.mode.title')}>
      {#each MODES as o (o.direction)}
        {@const [modeName, modeDescription] = tl(o.key)}
        <OptionRow icon={o.icon} title={modeName} description={modeDescription} selected={direction === o.direction} onclick={() => (direction = o.direction)} />
      {/each}
    </div>
  {/if}

  <div class="navigation">
    {#if step > 1 || !first}
      <span class="back">
        <Button text={step > 1 ? t('wizard.back') : t('wizard.cancel')} wide onclick={goBack} />
      </span>
    {/if}
    <span class="next">
      <Button
        variant="primary"
        text={step === 3 ? t('wizard.done') : t('wizard.next')}
        texts={[t('wizard.next'), t('wizard.done')]}
        wide
        disabled={busy}
        onclick={() => void next()}
      />
    </span>
  </div>
</Page>

<style>
  .progress {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .segment {
    height: 6px;
    border-radius: var(--r-xs);
    background: var(--surface-3);
  }
  .segment.done { background: var(--ink); }

  .description { font-size: var(--fs-md); color: var(--text-2); }
  .small { font-size: var(--fs-sm); color: var(--text-2); }
  .section { margin-top: var(--sp-2); font-size: var(--fs-base); font-weight: var(--fw-bold); }

  .avatar {
    display: grid;
    place-items: center;
    align-self: center;
    width: 76px;
    height: 76px;
    border-radius: var(--r-round);
    background: var(--swatch);
    color: #0f1f1a;              /* text on a color swatch (design.md 2.4) */
    font-family: var(--font-num);
    font-size: 2rem;
    font-weight: var(--fw-bold);
    line-height: 1;
    user-select: none;
  }
  .name {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-2);
  }
  /* equal columns: 3 in a row or 2 + 1 without stretching the last one to the full width */
  .suggestions {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--sp-2);
    margin-top: calc(var(--sp-1) * -1);
  }
  .suggestion { display: flex; min-width: 0; }
  .suggestion :global(.button) { font-weight: var(--fw-regular); }

  .options { display: flex; flex-direction: column; gap: var(--sp-2); }

  .game {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2) var(--sp-3);
    min-width: 0;
  }
  .file { display: flex; align-items: center; gap: var(--sp-3); flex: 1 1 160px; min-width: 0; }
  .game-icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: var(--r-md);
    background: var(--surface-3);
    color: var(--swatch);
  }
  .file-text { display: flex; flex-direction: column; min-width: 0; }
  .file-name { font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .game-actions { display: flex; gap: var(--sp-2); flex: none; }
  .color-button { display: inline-flex; align-items: center; gap: var(--sp-2); }
  .color-dot {
    width: 14px;
    height: 14px;
    flex: none;
    border-radius: var(--r-round);
    background: var(--swatch);
  }
  .expand { animation: wl-expand var(--t-in) var(--ease-enter); }

  .copy {
    padding: 0 14px;
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--surface);
  }

  .navigation {
    display: flex;
    gap: var(--sp-2);
    margin-top: var(--sp-2);
  }
  .back { display: flex; flex: 1 1 0; min-width: 0; }
  .next { display: flex; flex: 2 1 0; min-width: 0; }
</style>
