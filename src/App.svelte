<script lang="ts">
  // Main window: one window, screens mounted once (on first entry) and later only hidden
  // (docs/design.md 6.3). Transition: the new screen fades from 0.5 to 1 opacity in 100 ms, without
  // a slide (a 4 px slide looked like the window twitching). Core state: src/lib/state.svelte.ts.
  import { onMount, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import Toast from './lib/ui/toast.svelte';
  import FriendsPanel from './screens/friends-panel.svelte';
  import { startFriends } from './lib/friends.svelte';
  import { windowResized, panel, listenPanelWindow, panelWidth } from './lib/friends-panel.svelte';
  import * as api from './lib/api';
  import { SCREENS } from './screens/registry';
  import { core, ui, start, hideToast, type ScreenRoute } from './lib/state.svelte';
  import { resolveTheme, applyAccent, applyLargeText, applyTheme } from './lib/theme';
  import { t } from './lib/texts';
  import { language } from './lib/i18n.svelte';

  let startFailed = $state(false);
  const visited = new SvelteSet<ScreenRoute>(['main']);
  let current = $state<ScreenRoute>('main');
  let leaving = $state<ScreenRoute | null>(null);
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;

  // Friends panel (docs/design.md 8.16): full 288 px or a 64 px strip next to the screen column,
  // in the panel place (a slot in the panel color). Layout and the collapse transition are in
  // lib/friends-panel.svelte.ts: during a transition the main column has a frozen width and the
  // panel takes the rest of the window.
  const panelMode = $derived(panel.visible);
  const panelSide = $derived(panel.side);
  // the panel slot stays in the grid also while the panel is being turned off or on (empty background)
  const withSlot = $derived(panel.column !== null || panel.slot > 0);
  const columns = $derived.by(() => {
    if (!withSlot) return 'minmax(0, 1fr)';
    const main = panel.column === null ? 'minmax(0, 1fr)' : `${panel.column}px`;
    const side = panel.column === null ? `${panel.slot}px` : 'minmax(0, 1fr)';
    return panelSide === 'left' ? `${side} ${main}` : `${main} ${side}`;
  });
  // the toast and dropdowns are placed in the screen column, not over the panel
  $effect(() => {
    const w = panel.slot;
    const s = document.documentElement.style;
    s.setProperty('--panel-left', `${panelSide === 'left' ? w : 0}px`);
    s.setProperty('--panel-right', `${panelSide === 'right' ? w : 0}px`);
  });

  onMount(() => {
    const dark = matchMedia('(prefers-color-scheme: dark)');
    const onSchemeChange = () => (ui.systemDark = dark.matches);
    onSchemeChange();
    dark.addEventListener('change', onSchemeChange);
    const onResize = () => windowResized(window.innerWidth);
    window.addEventListener('resize', onResize);
    const stopFriends = startFriends();
    let stopPanelWindow: (() => void) | undefined;
    void listenPanelWindow().then((stop) => (stopPanelWindow = stop));
    start().catch((e) => {
      console.error('Interface start failed', e);
      startFailed = true;
    });
    return () => {
      dark.removeEventListener('change', onSchemeChange);
      window.removeEventListener('resize', onResize);
      stopFriends();
      stopPanelWindow?.();
    };
  });

  // Look from the person and profile settings: only CSS variables change
  $effect(() => {
    if (!ui.ready) return;
    const theme = resolveTheme(core.settings.theme, ui.systemDark);
    applyTheme(theme);
    // window and WebView2 background in the theme color: the part of the window uncovered by a
    // resize is not transparent (panel collapse)
    void api.windowTheme(theme === 'dark').catch(() => {});
    applyAccent(core.settings.profileColor, core.statics.palette);
    applyLargeText(core.settings.largeText);
    document.documentElement.dataset.ready = '1';
  });

  // Screen change: the previous one fades out, the new one comes in; visited screens stay mounted
  $effect(() => {
    const next = ui.route;
    untrack(() => {
      if (next === current) return;
      visited.add(next);
      leaving = current;
      current = next;
      clearTimeout(leaveTimer);
      leaveTimer = setTimeout(() => (leaving = null), 120); // after --t-out (100 ms)
    });
  });

  const paramsOf = (route: ScreenRoute) => ui.stack.findLast((e) => e.route === route)?.params ?? {};
</script>

<!-- language change: views are rebuilt in the new language (screen and navigation state stays in state.svelte.ts) -->
{#key language.code}
<div class="layout" data-panel={panelMode} data-panel-side={panelSide} style:grid-template-columns={columns}>
<main class="screens">
  {#if ui.ready}
    {#each visited as route (route)}
      {@const Screen = SCREENS[route].component}
      <div
        class="screen"
        data-screen={route}
        data-state={route === current ? 'active' : route === leaving ? 'leaving' : 'hidden'}
        inert={route !== current}
      >
        <Screen params={paramsOf(route)} active={route === current} />
      </div>
    {/each}
  {:else if startFailed}
    <p class="start-error">{t('common.unknown-error')}</p>
  {/if}
</main>
{#if withSlot}
  {#if panel.fixed && panelMode !== 'off'}
    <!-- in the app: the full panel always underneath, the strip laid over its edge on the column side -->
    <div class="panel-slot with-overlay" style:--panel-w="288px">
      <div class="underneath" inert={panel.overlay}><FriendsPanel narrow={false} /></div>
      {#if panel.overlay}<div class="overlay"><FriendsPanel narrow /></div>{/if}
    </div>
  {:else}
    <div class="panel-slot" style:--panel-w="{panelWidth(panelMode)}px">
      {#if panelMode !== 'off'}<FriendsPanel narrow={panelMode === 'narrow'} />{/if}
    </div>
  {/if}
{/if}
</div>

<Toast toast={ui.toast} onclose={() => hideToast()} />
{/key}

<style>
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: 100%;
    height: 100%;
    min-width: 0;
  }
  /* explicit places (an element with only grid-row would go to the first free column); the
     columns are set by the style from friends-panel.svelte.ts */
  .layout > .screens { grid-area: 1 / 1; }
  .panel-slot {
    grid-area: 1 / 2;
    display: grid;
    grid-template-columns: var(--panel-w);
    justify-content: start;
    min-width: 0;
    overflow: hidden;
    background: var(--surface);
  }
  .layout[data-panel-side='left'] > .screens { grid-area: 1 / 2; }
  .with-overlay { position: relative; }
  .underneath { display: grid; min-width: 0; min-height: 0; }
  .overlay { position: absolute; inset: 0 auto 0 0; width: 64px; display: grid; }
  .layout[data-panel-side='left'] .overlay { inset: 0 0 0 auto; }
  .layout[data-panel-side='left'] > .panel-slot { grid-area: 1 / 1; justify-content: end; }
  .screens {
    display: grid;
    height: 100%;
    min-width: 0;
    overflow: hidden;
  }
  .screen {
    grid-area: 1 / 1;
    min-width: 0;
    min-height: 0;
  }
  /* 26.11: a cross-fade of two screens (the old one fading out, the new one from zero) looked
     like lag; the old one disappears at once, the new one starts at half brightness and gets
     there in 100 ms */
  .screen[data-state='active'] { animation: screen-enter 100ms var(--ease-enter); }
  /* no slide: moving the content by 4 px on every screen change looked like the window
     twitching sideways (report of 26.11) */
  .screen[data-state='leaving'],
  .screen[data-state='hidden'] { visibility: hidden; }
  @keyframes screen-enter {
    from { opacity: 0.5; }
    to { opacity: 1; }
  }
  .start-error {
    align-self: center;
    justify-self: center;
    max-width: 420px;
    padding: var(--sp-4);
    color: var(--text-2);
    text-align: center;
  }
</style>
