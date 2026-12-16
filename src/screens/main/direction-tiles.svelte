<script lang="ts">
  // Mode tiles (docs/design.md 8.14, docs/texts.md 8.1): Keyboard, Gamepad, Treadmill, Training.
  // Height 78, the selected one neutral (--sel-bg background, 2 px --ink border). 4 in a row from
  // a 440 px container, 2 x 2 when narrower. A radio group: arrows change the choice, Tab enters
  // on the selected tile.
  import Icon, { type IconName } from '../../lib/ui/icon.svelte';
  import type { Direction } from '../../lib/contract';
  import * as api from '../../lib/api';
  import { core, attempt } from '../../lib/state.svelte';
  import { t, type TextKey } from '../../lib/texts';

  const MODES: Array<{ mode: Direction; icon: IconName; name: TextKey; about: TextKey }> = [
    { mode: 'keyboard', icon: 'keyboard', name: 'mode.keys.name', about: 'mode.keys.about' },
    { mode: 'gamepad', icon: 'pad', name: 'mode.pad.name', about: 'mode.pad.about' },
    { mode: 'treadmill', icon: 'walk', name: 'mode.walking.name', about: 'mode.walking.about' },
    { mode: 'training', icon: 'training', name: 'mode.training.name', about: 'mode.training.about' },
  ];

  const selected = $derived(core.settings.direction);
  const tiles = $derived(
    MODES.map((k) => {
      const dryRun = k.mode === 'treadmill' && core.settings.output === 'dry';
      const name = t(k.name);
      const about = t(dryRun ? 'mode.walking.about-trial' : k.about, { walk_key: core.settings.walkKey.name });
      return { ...k, nameText: name, aboutText: about, ariaLabel: t('mode.aria', { mode: name, description: about }) };
    }),
  );

  let group = $state<HTMLElement>();

  function choose(mode: Direction) {
    if (mode !== selected) attempt(api.settingsSet('direction', mode));
  }

  function onKey(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const i = MODES.findIndex((k) => k.mode === selected);
    const next = (i + step + MODES.length) % MODES.length;
    choose(MODES[next].mode);
    group?.querySelectorAll<HTMLButtonElement>('button')[next]?.focus();
  }
</script>

<div class="container">
  <div class="tiles" role="radiogroup" aria-label={t('main.control.modes')} bind:this={group} onkeydown={onKey} tabindex="-1">
    {#each tiles as k (k.mode)}
      <button
        type="button"
        class="tile"
        role="radio"
        aria-checked={k.mode === selected}
        aria-label={k.ariaLabel}
        tabindex={k.mode === selected ? 0 : -1}
        title={k.aboutText}
        onclick={() => choose(k.mode)}
      >
        <Icon name={k.icon} size={20} />
        <span class="name one-line">{k.nameText}</span>
        <span class="about one-line">{k.aboutText}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .container { container-type: inline-size; min-width: 0; }
  .tiles { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--sp-2); }
  @container (min-width: 440px) {
    .tiles { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  }
  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 0;
    height: 78px;
    padding: 0 8px;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--surface);
    color: var(--text);
    text-align: center;
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .tile:hover { background: var(--surface-2); }
  .tile[aria-checked='true'] {
    background: var(--sel-bg);
    border-color: var(--ink);
    box-shadow: inset 0 0 0 1px var(--ink); /* a 2 px border without moving the content */
  }
  .name { max-width: 100%; margin-top: 2px; font-size: 0.9375rem; font-weight: var(--fw-bold); line-height: var(--lh-tight); }
  .about { max-width: 100%; font-size: var(--fs-cap); color: var(--text-2); line-height: var(--lh-tight); }
</style>
