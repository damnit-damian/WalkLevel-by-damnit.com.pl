<script lang="ts">
  // Screen: Game profile, new (route 'profileNew') and editing (route 'profile', params.profileId,
  // without it the active profile). Based on bieznia/gui/ekrany/profil.py, docs/design.md 3 and 8.14,
  // docs/texts.md 11. Editing saves itself (the name 500 ms after the last letter and on leaving the
  // field, the rest at once); a new profile is created only by the "Create…" button, the only
  // accent on the screen. The screen is mounted once: on every entry the form reloads its data.
  import { untrack } from 'svelte';
  import Page from '../lib/ui/page.svelte';
  import Card from '../lib/ui/card.svelte';
  import Button from '../lib/ui/button.svelte';
  import Switch from '../lib/ui/switch.svelte';
  import SegmentedControl from '../lib/ui/segmented-control.svelte';
  import TextField from '../lib/ui/text-field.svelte';
  import Icon from '../lib/ui/icon.svelte';
  import ColorPalette from './game-profile/color-palette.svelte';
  import IconGrid from './game-profile/icon-grid.svelte';
  import ProfileIcon from './game-profile/profile-icon.svelte';
  import SaveStatus from './game-profile/save-status.svelte';
  import * as api from '../lib/api';
  import { core, ui, back, attempt, type ScreenProps } from '../lib/state.svelte';
  import { t } from '../lib/texts';
  import type * as K from '../lib/contract';

  let { params, active }: ScreenProps = $props();

  // One component serves two routes; the screen is mounted when its route is the current one.
  const isNew = untrack(() => ui.route) === 'profileNew';

  const person = $derived(core.people.people.find((o) => o.id === core.people.activePersonId));
  const activeProfile = $derived(person?.profiles.find((p) => p.id === core.people.activeProfileId));

  // --- editing: the profile from the core state (after removal the last view stays while leaving) ---
  const profileId = $derived(isNew ? '' : (params.profileId ?? core.people.activeProfileId));
  const owner = $derived(core.people.people.find((o) => o.profiles.some((p) => p.id === profileId)));
  const profile = $derived(owner?.profiles.find((p) => p.id === profileId));
  let last = $state<K.GameProfile | null>(null);
  $effect(() => {
    if (profile) last = profile;
  });
  const edited = $derived(profile ?? last);

  // --- form ---
  let name = $state('');
  let color = $state<K.ColorName>('Mięta');
  let iconColor = $state<K.ColorName | null>(null);
  let glyph = $state<string | null>(null);
  let pick = $state<K.GamePick | null>(null);
  let startFrom = $state<'copy' | 'default'>('copy');
  let busy = $state(false);
  let saveCount = $state(0);
  let nameTimer: ReturnType<typeof setTimeout> | undefined;

  function load(id: string) {
    clearTimeout(nameTimer);
    if (isNew) {
      name = '';
      color = core.statics.defaultColor;
      iconColor = null;
      glyph = core.statics.glyphs[0]?.code ?? null;
      pick = null;
      startFrom = 'copy';
    } else {
      name = core.people.people.flatMap((o) => o.profiles).find((p) => p.id === id)?.name ?? '';
    }
  }

  // entering the screen (or another profile to edit): fresh data
  $effect(() => {
    if (!active) return;
    const id = profileId;
    untrack(() => load(id));
  });
  // leaving: a pending name gets saved, an unused game disappears from the temporary files
  $effect(() => {
    if (active) return;
    untrack(() => {
      void saveName();
      dropPick();
    });
  });

  function dropPick() {
    if (pick) void attempt(api.gamePickDiscard(pick.pickId));
    pick = null;
  }

  // --- view (new: the draft; editing: the core state) ---
  const viewColor = $derived(isNew ? color : (edited?.color ?? color));
  const viewIconColor = $derived(isNew ? iconColor : (edited?.iconColor ?? null));
  const viewUrl = $derived(isNew ? (glyph ? null : (pick?.icon.url ?? null)) : (edited?.icon.url ?? null));
  const viewGlyph = $derived(isNew ? (glyph ?? pick?.icon.glyph ?? null) : (edited?.icon.glyph ?? null));
  const chosenGlyph = $derived(viewUrl ? null : viewGlyph);
  const game = $derived.by(() => {
    if (isNew) return pick ? { file: pick.exeName, folder: pick.folderName } : null;
    const parts = edited?.exe?.split(/[\\/]/).filter(Boolean) ?? [];
    return parts.length ? { file: parts[parts.length - 1], folder: parts[parts.length - 2] ?? '' } : null;
  });
  const fromGame = $derived(isNew ? !!pick && glyph === null : !!edited?.icon.url);

  // --- saving while editing ---
  async function update(patch: K.ProfilePatch): Promise<boolean> {
    if (isNew || !edited) return false;
    const ok = await attempt(api.profileUpdate(edited.id, patch).then(() => true));
    if (ok) saveCount++;
    return !!ok;
  }

  function nameTyped() {
    if (isNew) return;
    clearTimeout(nameTimer);
    nameTimer = setTimeout(saveName, 500);
  }

  async function saveName() {
    clearTimeout(nameTimer);
    if (isNew || !profile) return;
    const n = name.trim();
    if (n && n !== profile.name) await update({ name: n });
  }

  // leaving the field: an empty name is not saved, so the saved one comes back (the field does not stay empty)
  async function nameDone() {
    await saveName();
    if (!isNew && profile && !name.trim()) name = profile.name;
  }

  function changeColor(k: K.ColorName) {
    if (isNew) color = k;
    else void update({ color: k });
  }

  function changeGlyph(z: string) {
    if (isNew) glyph = z;
    else void update({ glyph: z });
  }

  async function pickGame(kind: K.GamePickKind) {
    if (busy) return;
    busy = true;
    const w = await attempt(api.gamePick(kind));
    busy = false;
    if (!w) return;
    if (isNew) {
      dropPick();
      pick = w;
      name = w.name;
      color = w.iconColor;
      iconColor = w.iconColor;
      glyph = null;
    } else {
      const noName = !name.trim();
      if (noName) name = w.name;
      const ok = await update({ pickId: w.pickId, color: w.iconColor, ...(noName ? { name: w.name } : {}) });
      // a game that was not accepted does not stay in the temporary files
      if (!ok) void attempt(api.gamePickDiscard(w.pickId));
    }
  }

  async function create() {
    if (busy) return;
    busy = true;
    const id = await attempt(
      api.profileCreate({
        name: name.trim() || t('profile.default-name'),
        color,
        iconColor,
        glyph,
        pickId: pick?.pickId ?? null,
        copyFromActive: startFrom === 'copy',
      }),
    );
    busy = false;
    if (id === undefined) return;
    pick = null; // the icon belongs to the profile now
    back();
  }

  async function duplicate() {
    if (!edited || busy) return;
    busy = true;
    const id = await attempt(api.profileDuplicate(edited.id));
    busy = false;
    if (id !== undefined) back();
  }

  async function remove() {
    if (!edited || busy) return;
    busy = true;
    const ok = await attempt(api.profileRemove(edited.id).then(() => true));
    busy = false;
    if (ok) back();
  }
</script>

<Page
  title={isNew ? t('profile.title-new') : t('profile.title-edit')}
  subtitle={isNew ? (person?.name ?? '') : (edited?.name ?? '')}
>
  {#if isNew || edited}
    <Card title={t('profile.game')}>
      {#if game}
        <div class="game">
          <span class="file"><Icon name="file" size={20} /></span>
          <span class="game-text">
            <span class="game-file one-line wrap-anywhere" title={game.file}>{game.file}</span>
            {#if game.folder}
              <span class="game-folder one-line" title={game.folder}>{t('profile.game-folder', { folder: game.folder })}</span>
            {/if}
          </span>
          <Button text={t('profile.change')} disabled={busy} onclick={() => pickGame('folder')} />
        </div>
        {#if fromGame}<p class="hint">{t('profile.from-game')}</p>{/if}
      {:else}
        <p class="hint">{t('profile.browse-about')}</p>
        <div class="row wide">
          <Button icon="folder" text={t('profile.browse-folder')} disabled={busy} onclick={() => pickGame('folder')} />
          <Button
            icon="file"
            text={t('profile.browse-file')}
            title={t('profile.browse-hint')}
            disabled={busy}
            onclick={() => pickGame('file')}
          />
        </div>
      {/if}
    </Card>

    <Card title={t('profile.name')}>
      <div class="name">
        <ProfileIcon color={viewColor} glyph={viewGlyph} url={viewUrl} />
        <div class="field">
          <TextField
            bind:value={name}
            ariaLabel={t('profile.name')}
            placeholder={t('profile.name-example')}
            oninput={nameTyped}
            onblur={nameDone}
            onenter={nameDone}
          />
        </div>
      </div>
      {#if !isNew && edited && core.app.accountsEnabled}
        <Switch
          checked={edited.online}
          title={t('profile.online')}
          description={t('profile.online-about')}
          onchange={(v) => update({ online: v })}
        />
      {/if}
    </Card>

    <Card title={t('profile.color')}>
      <ColorPalette value={viewColor} fromIcon={viewIconColor} label={t('profile.color')} onchange={changeColor} />
    </Card>

    <Card title={t('profile.icon')}>
      <IconGrid value={chosenGlyph} label={t('profile.icon')} onchange={changeGlyph} />
    </Card>

    {#if isNew}
      <Card title={t('profile.start-from')}>
        <SegmentedControl
          label={t('profile.start-from')}
          bind:value={startFrom}
          options={[
            { value: 'copy', label: t('profile.start-copy') },
            { value: 'default', label: t('profile.start-default') },
          ]}
        />
        <p class="hint variants">
          <span class:invisible={startFrom !== 'copy'}>{t('profile.start-about', { profile: activeProfile?.name ?? '' })}</span>
          <span class:invisible={startFrom !== 'default'}>{t('profile.start-default-about')}</span>
        </p>
      </Card>
      <Button variant="primary" wide text={t('profile.create')} disabled={busy} onclick={create} />
    {:else}
      <SaveStatus count={saveCount} />
      <div class="row">
        <Button text={t('profile.duplicate')} disabled={busy} onclick={duplicate} />
        {#if (owner?.profiles.length ?? 0) > 1}
          <Button variant="confirm" text={t('profile.remove')} disabled={busy} onclick={remove} />
        {/if}
      </div>
    {/if}
  {/if}
</Page>

<style>
  .hint { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }
  .row { display: flex; flex-wrap: wrap; gap: var(--sp-2); }
  .row > :global(*) { flex: 1 1 160px; }
  /* longer labels: in a narrow window one under the other instead of being cut */
  .wide > :global(*) { flex-basis: 200px; }

  .game {
    display: grid;
    grid-template-columns: 38px minmax(0, 1fr) auto;
    gap: var(--sp-3);
    align-items: center;
  }
  .file {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    color: var(--text-2);
  }
  .game-text { display: flex; flex-direction: column; min-width: 0; }
  .game-file { font-weight: var(--fw-semibold); line-height: var(--lh-tight); }
  .game-folder { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }

  .name { display: flex; align-items: center; gap: var(--sp-3); min-width: 0; }
  .field { flex: 1; min-width: 0; }
  /* a long game name in a narrow window: an ellipsis while the field has no focus */
  .field :global(input) { text-overflow: ellipsis; }

  /* both descriptions in one cell: changing the choice does not change the card height */
  .variants { display: grid; }
  .variants > span { grid-area: 1 / 1; }
  .invisible { visibility: hidden; }
</style>
