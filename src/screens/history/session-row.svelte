<script lang="ts">
  // Session row in History (docs/design.md 9.6): profile icon 32 | "Today 18:20 · Profile" on one
  // line + "5 432 steps · 42 min · 3.1 km/h" wrapping | eye "hide on the online account" (when the
  // session's person has an account). A click on the row opens the details; the eye is a separate button.
  import type { SessionRow } from '../../lib/contract';
  import { duration, t, tl } from '../../lib/texts';
  import { num } from '../../lib/format';
  import Icon from '../../lib/ui/icon.svelte';
  import ProfileIcon from './profile-icon.svelte';
  import { dayLabel, clockTime } from './dates';

  interface Props {
    session: SessionRow;
    /** History of all people: the title also has the person's name. */
    everyone: boolean;
    now: Date;
    onopen: () => void;
    oneye: (hidden: boolean) => void;
  }
  let { session, everyone, now, onopen, oneye }: Props = $props();

  const HIDDEN_GLYPH = '\ued1a'; // Segoe Fluent "Hide", crossed-out eye

  const when = $derived({ day: dayLabel(session.start, now), time: clockTime(session.start) });
  const texts = $derived(
    tl(everyone ? 'history.sessions.row' : 'history.sessions.row-mine', {
      ...when,
      person: session.personName,
      profile: session.profileName,
      steps: session.steps,
      duration: duration(session.activeS),
      kmh: num(session.avgKmh, 1),
    }),
  );
  const hidden = $derived(session.online?.hidden ?? false);
  const eyeLabel = $derived(t(hidden ? 'session.online.show' : 'session.online.hide'));
</script>

<li class="row session-row">
  <button type="button" class="open" aria-label={t('history.sessions.aria', when)} onclick={onopen}>
    <ProfileIcon icon={session.icon} size={32} />
    <span class="text">
      <span class="title one-line wrap-anywhere" title={texts[0]}>{texts[0]}</span>
      <span class="description">{texts[1]}</span>
    </span>
  </button>
  {#if session.online}
    <button
      type="button"
      class="eye"
      class:hidden
      aria-label={eyeLabel}
      title={eyeLabel}
      onclick={() => oneye(!hidden)}
    >
      {#if hidden}<Icon glyph={HIDDEN_GLYPH} />{:else}<Icon name="eye" />{/if}
    </button>
  {/if}
</li>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sp-1);
    min-height: var(--row-h);
  }
  :global(.session-row + .session-row) { border-top: 1px solid var(--line); }
  .open {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    min-width: 0;
    min-height: var(--row-h);
    padding: 6px 8px;
    margin-inline: -8px 0;
    border-radius: var(--r-md);
    text-align: start;
    transition: background-color var(--t-color) linear;
  }
  .open:hover { background: var(--surface-2); }
  .text { display: flex; flex-direction: column; min-width: 0; flex: 1; }
  .title { font-size: var(--fs-base); font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .eye {
    display: grid;
    place-items: center;
    width: var(--icon-btn);
    height: var(--icon-btn);
    border: 1px solid transparent;
    border-radius: var(--r-md);
    color: var(--text-2);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear,
      color var(--t-color) linear;
  }
  .eye:hover { background: var(--surface-2); border-color: var(--control); color: var(--text); }
  .eye.hidden { color: var(--text); }
</style>
