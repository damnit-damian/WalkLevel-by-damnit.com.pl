<script lang="ts">
  // Friends panel footer (docs/design.md 8.16): my badge, nickname and status for friends; a click
  // opens the menu (dropdown as in 8.14): "My profile" (my profile as others see it), "Show game and
  // pace" / "Show only that I'm walking" / "Invisible" and the "Description for friends" field
  // (Enter saves, the error goes under the field). The status is the same setting as in Online
  // account > My account.
  import RarityBadge, { levelRarity } from '../../lib/ui/rarity-badge.svelte';
  import Icon from '../../lib/ui/icon.svelte';
  import TextField from '../../lib/ui/text-field.svelte';
  import * as api from '../../lib/api';
  import { core, attempt } from '../../lib/state.svelte';
  import { liveStatusText, t } from '../../lib/texts';
  import { rankForLevel, tryCommand } from '../online/helpers';
  import type { LiveStatus } from '../../lib/contract';

  interface Props {
    narrow: boolean;
    open: boolean;
    ontoggle: () => void;
    onclose: () => void;
  }
  let { narrow, open, ontoggle, onclose }: Props = $props();

  const DESCRIPTION_MAX = 40;
  const STATUSES: LiveStatus[] = ['wszystko', 'chodze', 'niewidoczny'];
  const account = $derived(core.account);
  const level = $derived(core.levels?.level ?? 1);
  const rank = $derived(rankForLevel(core.statics.definitions, level));
  const me = $derived(t('panel.person', { pseudonim: account.name, poziom: level, ranga: rank?.name ?? '' }));

  let description = $state('');
  let descriptionError = $state('');
  $effect(() => {
    if (open) {
      description = account.description;
      descriptionError = '';
    }
  });

  async function choose(s: LiveStatus) {
    onclose();
    if (s !== account.liveStatus) await attempt(api.accountSetLiveStatus(s));
  }
  function myProfile() {
    onclose();
    if (!account.userId || account.busy.includes('person')) return;
    void attempt(api.onlinePersonOpen(account.userId));
  }
  async function saveDescription() {
    const r = await tryCommand(api.accountSetDescription(description));
    if (r.ok) onclose();
    else descriptionError = r.fields.description || r.error || Object.values(r.fields)[0] || '';
  }
</script>

<footer class="panel-footer" class:narrow>
  <span class="mine" title={me}>
    <RarityBadge rarity={levelRarity(level)} number={level} size={34} label={me} />
  </span>
  {#if !narrow}
    <button
      type="button"
      class="status"
      aria-haspopup="menu"
      aria-expanded={open}
      aria-label={t('panel.status')}
      onclick={ontoggle}
    >
      <span class="body">
        <span class="nick one-line wrap-anywhere" title={account.name}>{account.name}</span>
        <span class="line">
          <Icon name={account.liveStatus === 'niewidoczny' ? 'eye' : 'walk'} size={12} />
          {#if account.description}
            <span class="one-line wrap-anywhere about" title={account.description}>{account.description}</span>
          {:else}
            <span class="one-line">{liveStatusText(account.liveStatus)}</span>
          {/if}
        </span>
      </span>
      <span class="arrow"><Icon name="up" size={12} /></span>
    </button>
  {/if}

  {#if open && !narrow}
    <div class="menu" role="menu" aria-label={t('panel.status')}>
      <button
        type="button"
        class="item action"
        role="menuitem"
        disabled={!account.userId || account.busy.includes('person')}
        onclick={myProfile}
      >
        <span class="mark"><Icon name="account" size={16} /></span>
        <span class="title">{t('panel.my-profile')}</span>
      </button>
      <hr />
      {#each STATUSES as s (s)}
        <button
          type="button"
          class="item"
          role="menuitemradio"
          aria-checked={account.liveStatus === s}
          disabled={account.busy.includes('live')}
          onclick={() => choose(s)}
        >
          <span class="mark"><Icon name="check" size={14} /></span>
          <span class="item-text">
            <span class="title">{liveStatusText(s)}</span>
            <span class="note">{liveStatusText(s, 'about')}</span>
          </span>
        </button>
      {/each}
      <hr />
      <div class="description-field">
        <TextField
          bind:value={description}
          label={t('panel.about', { liczba: DESCRIPTION_MAX })}
          placeholder={t('panel.about-hint')}
          maxlength={DESCRIPTION_MAX}
          error={descriptionError}
          oninput={() => (descriptionError = '')}
          onenter={saveDescription}
        />
      </div>
    </div>
  {/if}
</footer>

<style>
  .panel-footer {
    position: relative;
    display: grid;
    grid-template-columns: 34px minmax(0, 1fr);
    gap: 10px;
    align-items: center;
    min-height: 64px;
    padding: 8px 10px 8px 16px;
    border-top: 1px solid var(--line);
    background: var(--surface);
  }
  .narrow { grid-template-columns: 34px; justify-content: center; padding: 14px 0; }
  .mine { display: grid; place-items: center; width: 34px; height: 34px; }
  .status {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 6px;
    align-items: center;
    min-width: 0;
    margin: -6px 0 -6px -8px;
    padding: 6px 8px;
    border-radius: 8px;
    text-align: start;
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .status:hover,
  .status[aria-expanded='true'] { background: var(--surface-2); }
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
  .arrow { color: var(--text-2); }

  /* dropdown (design.md 8.14): --surface-2, --control border, radius 12, shadow */
  .menu {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: calc(100% + 6px);
    z-index: 30;
    display: grid;
    gap: 2px;
    max-height: calc(100vh - 140px);
    overflow-y: auto;
    padding: 6px;
    border: 1px solid var(--control);
    border-radius: var(--r-lg);
    background: var(--surface-2);
    box-shadow: var(--shadow-pop);
    animation: wl-expand var(--t-in) var(--ease-enter);
  }
  .item {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr);
    gap: 10px;
    align-items: start;
    min-height: 42px;
    padding: 8px 10px;
    border-radius: 8px;
    text-align: start;
    color: var(--text);
    transition: background-color var(--t-color) linear;
  }
  .item:hover { background: color-mix(in srgb, var(--text) 10%, transparent); }
  .mark { padding-top: 1px; visibility: hidden; }
  .item[aria-checked='true'] .mark { visibility: visible; }
  .action { align-items: center; }
  .action .mark { padding-top: 0; visibility: visible; }
  .action:disabled { color: var(--text-2); }
  .action:disabled:hover { background: none; }
  .item-text { display: grid; gap: 2px; min-width: 0; }
  .title { font-size: var(--fs-md); line-height: var(--lh-tight); }
  .item[aria-checked='true'] .title { font-weight: var(--fw-bold); }
  .note { font-size: var(--fs-xs); color: var(--text-2); line-height: var(--lh-tight); }
  hr { margin: 4px 6px; border: 0; border-top: 1px solid var(--control); opacity: 0.6; }
  .description-field { padding: 4px 6px; min-width: 0; }
</style>
