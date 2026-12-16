<script lang="ts">
  // Key assignment button (docs/design.md 8.14 "Button with a key"): "Walk key: W".
  // Click -> "…: press a key…", the next key goes to the core (key_set); Esc, a click outside or
  // a second click cancels. `combinations` (toggle, faster, slower): held Ctrl/Alt/Shift wait for
  // the actual key. Width = the longest of the labels, so the button does not jump.
  import Button from '../../lib/ui/button.svelte';
  import { t } from '../../lib/texts';
  import { attempt } from '../../lib/state.svelte';
  import * as api from '../../lib/api';
  import type { KeyCapture, KeyRole } from '../../lib/contract';

  interface Props {
    role: KeyRole;
    roleName: string;
    keyName: string;
    combinations?: boolean;
  }
  let { role, roleName, keyName, combinations = false }: Props = $props();

  const MODIFIERS: Record<string, string> = {
    ControlLeft: 'Ctrl', ControlRight: 'Ctrl', AltLeft: 'Alt', AltRight: 'Alt', ShiftLeft: 'Shift', ShiftRight: 'Shift',
  };

  let waiting = $state(false);
  let pressed = $state('');
  let root: HTMLElement;

  const text = $derived(
    !waiting
      ? t('key.button', { rola: roleName, klawisz: keyName })
      : pressed
        ? t('key.waiting-combination', { rola: roleName, wcisniete: pressed })
        : t('key.waiting', { rola: roleName }),
  );
  const texts = $derived([
    ...new Set([
      text,
      t('key.button', { rola: roleName, klawisz: keyName }),
      t('key.waiting', { rola: roleName }),
      t('key.button', { rola: roleName, klawisz: combinations ? 'Ctrl+Shift+F10' : 'Shift' }),
    ]),
  ]);

  function held(e: KeyboardEvent) {
    return [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift'].filter(Boolean).join('+');
  }

  function finish(cancel: boolean) {
    if (!waiting) return;
    waiting = false;
    pressed = '';
    if (cancel) void attempt(api.keyCapture(null));
  }

  function begin() {
    if (waiting) return finish(true);
    waiting = true;
    pressed = '';
    void attempt(api.keyCapture(role));
  }

  $effect(() => {
    if (!waiting) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.repeat) return;
      if (e.code === 'Escape') return finish(true);
      if (combinations && (e.code in MODIFIERS || e.key === 'Meta')) {
        pressed = held(e);
        return;
      }
      const k: KeyCapture = {
        code: e.code, key: e.key, ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, meta: e.metaKey, location: e.location,
      };
      finish(false);
      void attempt(api.keySet(role, k));
    };
    const onKeyUp = (e: KeyboardEvent) => {
      e.preventDefault();
      if (combinations) pressed = held(e);
    };
    const outside = (e: PointerEvent) => {
      if (!root.contains(e.target as Node)) finish(true);
    };
    const onBlur = () => finish(true);
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('keyup', onKeyUp, true);
    window.addEventListener('pointerdown', outside, true);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('keyup', onKeyUp, true);
      window.removeEventListener('pointerdown', outside, true);
      window.removeEventListener('blur', onBlur);
    };
  });

  // Collapsing the category during assignment: the core goes back to the normal shortcut
  $effect(() => () => finish(true));
</script>

<div class="key" bind:this={root}>
  <Button
    wide
    {text}
    {texts}
    label={waiting ? text : t('key.aria', { rola: roleName, klawisz: keyName })}
    title={t('key.hint')}
    onclick={begin}
  />
</div>

<style>
  .key { min-width: 0; }
</style>
