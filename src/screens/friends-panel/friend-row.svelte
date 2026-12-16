<script lang="ts">
  // Friend row in the panel (docs/design.md 8.16): level badge 34 | nickname, activity, 8 px XP bar
  // (--ink) with a counter. Walking: "World of Warcraft · 3.4 km/h", "Training · …", "In a game · …"
  // (game hidden), counter "+152 XP" from the session; the others: steps this week or the
  // description in italics and % to the next level. Hidden level: the nickname initial in a circle,
  // no bar. Narrow strip: just the badge (a "walking now" dot in the corner), the rest in the
  // tooltip. Click opens the profile, right click the menu (handled by the panel). Values change in
  // place (keyed list).
  import RarityBadge, { levelRarity } from '../../lib/ui/rarity-badge.svelte';
  import Icon from '../../lib/ui/icon.svelte';
  import InitialAvatar from '../../lib/ui/initial-avatar.svelte';
  import XpBar from '../../lib/ui/xp-bar.svelte';
  import { core } from '../../lib/state.svelte';
  import { t } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { liveXp } from '../../lib/friends.svelte';
  import { levelBounds, rankForLevel } from '../online/helpers';
  import type { Friend } from '../../lib/contract';

  interface Props {
    f: Friend;
    narrow: boolean;
    /** The context menu is open for this row. */
    expanded?: boolean;
    onopen: (f: Friend) => void;
    onmenu: (f: Friend, x: number, y: number) => void;
  }
  let { f, narrow, expanded = false, onopen, onmenu }: Props = $props();

  const defs = $derived(core.statics.definitions);
  const live = $derived(liveXp(f, defs.xpPerKm));
  // level from live XP (a level-up during the session shows at once); without XP the server level
  const level = $derived.by(() => {
    if (live.xp === null) return f.level;
    let n = 1;
    while (n < defs.levelsXp.length && defs.levelsXp[n] <= live.xp) n++;
    return Math.max(n, f.level ?? 1);
  });
  const rank = $derived(level === null ? null : rankForLevel(defs, level));
  const progress = $derived.by(() => {
    if (level === null || live.xp === null) return null;
    const b = levelBounds(defs, level);
    return b.to > b.from ? Math.min(1, Math.max(0, (live.xp - b.from) / (b.to - b.from))) : 1;
  });
  const kmh = $derived(f.live ? num(f.live.kmh, 1) : '');
  // "World of Warcraft · 3.4 km/h": game name in bold (pattern from texts.md, split at a marker)
  const [beforeGame, afterGame] = t('panel.game', { gra: '{GRA}', kmh: '{KMH}' }).split('{GRA}');
  const activity = $derived.by(() => {
    if (!f.live) return '';
    if (f.live.mode === 'trening') return t('panel.training', { kmh });
    if (f.live.mode === 'gra') return f.live.game ? t('panel.game', { gra: f.live.game, kmh }) : t('panel.in-game', { kmh });
    return t('panel.walking-pace', { kmh });
  });
  // "today 3,200 steps · week 31,240" when the server sent today's steps (> 0)
  const week = $derived(
    f.today && f.today.steps > 0
      ? t('panel.today-week', { dzis: f.today.steps, tydzien: f.week.steps })
      : t('panel.week', { kroki: f.week.steps }),
  );
  const counter = $derived(
    f.live && live.fromSession !== null
      ? t('panel.xp-session', { xp: num(live.fromSession) })
      : progress === null
        ? ''
        : t('panel.xp-percent', { procent: Math.floor(progress * 100) }),
  );
  const tooltip = $derived(
    [
      level === null ? `${f.name} · ${t('online.level-hidden')}` : t('panel.person', { pseudonim: f.name, poziom: level, ranga: rank?.name ?? '' }),
      activity,
    ]
      .filter(Boolean)
      .join(' · '),
  );

  // collapsed strip: walking - "Ola · walking now · World of Warcraft · 3.4 km/h" (as far as the
  // server tells), otherwise "Ola · 31,240 steps this week"
  const stripTitle = $derived.by(() => {
    if (!f.live) return t('panel.bar-week', { pseudonim: f.name, kroki: f.week.steps });
    const what = f.live.mode === null ? t('field.kmh', { kmh }) : activity;
    return `${t('panel.bar-walking', { pseudonim: f.name })} · ${what}`;
  });

  function menu(e: MouseEvent) {
    e.preventDefault();
    onmenu(f, e.clientX, e.clientY);
  }
</script>

<button
  type="button"
  class="row"
  class:narrow
  data-id={f.id}
  data-walking={f.live ? '1' : '0'}
  aria-expanded={expanded ? 'true' : undefined}
  aria-label={narrow ? stripTitle : undefined}
  title={narrow ? stripTitle : tooltip}
  onclick={() => onopen(f)}
  oncontextmenu={menu}
>
  <span class="badge">
    {#if level === null}
      <InitialAvatar name={f.name} label={narrow ? undefined : t('online.level-hidden')} />
    {:else}
      <RarityBadge
        rarity={levelRarity(level)}
        number={level}
        size={34}
        label={t('leveling.rank-aria', { poziom: level, ranga: rank?.name ?? '' })}
      />
    {/if}
    {#if narrow && f.live}<span class="status-dot" aria-hidden="true"></span>{/if}
  </span>
  {#if !narrow}
    <span class="body">
      <span class="nick one-line wrap-anywhere">{f.name}</span>
      <span class="line">
        {#if f.live}
          <Icon name={f.live.mode === 'trening' ? 'training' : 'walk'} size={12} />
          {#if f.live.mode === 'gra' && f.live.game}
            {#if beforeGame}<span class="fixed">{beforeGame}</span>{/if}
            <b class="one-line wrap-anywhere game" title={f.live.game}>{f.live.game}</b>
            <span class="fixed">{afterGame.replace('{KMH}', kmh)}</span>
          {:else}
            <span class="one-line wrap-anywhere">{activity}</span>
          {/if}
        {:else if f.description}
          <span class="one-line wrap-anywhere about">{f.description}</span>
        {:else}
          <span class="one-line" title={week}>{week}</span>
        {/if}
      </span>
      {#if progress !== null && live.xp !== null}
        <span class="xp">
          <XpBar
            value={progress}
            height={8}
            segments={0}
            label={t('panel.xp-aria', { xp: num(live.xp), procent: Math.floor(progress * 100), nastepny: (level ?? 1) + 1 })}
          />
          <span class="counter num" class:walking={!!f.live}>{counter}</span>
        </span>
      {/if}
    </span>
  {/if}
</button>

<style>
  .row {
    display: grid;
    grid-template-columns: 34px minmax(0, 1fr);
    gap: 10px;
    align-items: center;
    width: 100%;
    min-height: 56px;
    padding: 7px 8px;
    border-radius: 8px;
    text-align: start;
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .row:hover,
  .row[aria-expanded='true'] { background: var(--surface-2); }
  .narrow {
    grid-template-columns: 34px;
    justify-content: center;
    min-height: 50px;
    padding: 8px 0;
    border-radius: 0;
  }
  .badge { position: relative; display: grid; place-items: center; width: 34px; height: 34px; }
  /* "walking now" in the collapsed strip: status dot in the walk colour with a ring in the panel
     colour, in the corner of the badge */
  .status-dot {
    position: absolute;
    right: -3px;
    bottom: -3px;
    width: 14px;
    height: 14px;
    border: 2px solid var(--surface);
    border-radius: var(--r-round);
    background: var(--zone-walk);
  }
  .body { display: grid; gap: 2px; min-width: 0; }
  .nick { font-size: 0.9375rem; font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .line {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: var(--fs-sm);
    color: var(--text-2);
    line-height: var(--lh-tight);
  }
  .line :global(.icon-glyph) { color: var(--text); }
  .about { font-style: italic; }
  /* the game name shortens with an ellipsis, the pace always stays visible */
  .game { flex: 0 1 auto; color: var(--text); font-weight: var(--fw-semibold); }
  .fixed { flex: none; white-space: pre; }
  .xp { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; align-items: center; margin-top: 3px; }
  .counter {
    min-width: 52px;
    font-size: var(--fs-xs);
    font-weight: var(--fw-bold);
    color: var(--text-2);
    text-align: end;
  }
  .counter.walking { color: var(--text); }
</style>
