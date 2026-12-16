<script lang="ts">
  // Results split by game (docs/design.md 9.4): game name with an ellipsis | steps and "km · duration"
  // in two right-aligned lines. Most steps first; "Other games (N)" at the end (person's profile:
  // games beyond the list, without names).
  import type { GameTotals, OtherGames } from '../../lib/contract';
  import Stats from './stats.svelte';
  import { duration, t } from '../../lib/texts';
  import { num } from '../../lib/format';
  import { km1 } from './helpers';

  let { games, others = null }: { games: GameTotals[]; others?: OtherGames | null } = $props();
  const sorted = $derived([...games].sort((a, b) => b.steps - a.steps));
</script>

<ul class="games">
  {#each sorted as g (g.gameId ?? g.game)}
    {@const name = g.game.trim() || t('online-profile.no-game')}
    <li class="game">
      <span class="name one-line" class:unnamed={!g.game.trim()} title={name}>{name}</span>
      <Stats
        value={num(g.steps)}
        unit={t('ranking.row.steps-word', { kroki: g.steps })}
        below={`${t('ranking.row.km', { km: km1(g.distanceKm) })} · ${duration(g.activeS)}`}
      />
    </li>
  {/each}
  {#if others}
    {@const name = t('online-profile.other-games', { liczba: others.games })}
    <li class="game">
      <span class="name one-line unnamed" title={name}>{name}</span>
      <Stats
        value={num(others.steps)}
        unit={t('ranking.row.steps-word', { kroki: others.steps })}
        below={`${t('ranking.row.km', { km: km1(others.distanceKm) })} · ${duration(others.activeS)}`}
      />
    </li>
  {/if}
</ul>

<style>
  .games { display: flex; flex-direction: column; }
  .game {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-3);
    align-items: center;
    min-height: 48px;
    padding-block: 6px;
    border-top: 1px solid var(--line);
  }
  .name { font-size: var(--fs-base); }
  .unnamed { color: var(--text-2); }
</style>
