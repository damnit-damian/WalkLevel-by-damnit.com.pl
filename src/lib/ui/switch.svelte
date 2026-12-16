<script lang="ts">
  // Switch (docs/design.md 8.2): neutral (on = --ink), the whole row is a <label>.
  import { revertOnFailure } from './control-result';
  interface Props {
    checked?: boolean;
    /** Title of the settings row (without it, just the switch with `label`). */
    title?: string;
    description?: string;
    /** Accessible name when there is no title. */
    label?: string;
    disabled?: boolean;
    /**
     * `fromKeyboard`: Enter or Space (a click without a pointer, `detail === 0`).
     * Returning a promise that resolves to `false` (failed command, see `succeeded`) switches back.
     */
    onchange?: (checked: boolean, fromKeyboard: boolean) => unknown;
    /**
     * After a mouse click the focus does not stay on the switch, so keys that a gamepad mapper
     * sends to the WalkLevel window (Enter, Space) cannot flip it by accident.
     */
    blurOnClick?: boolean;
  }
  let { checked = $bindable(false), title, description, label, disabled = false, onchange, blurOnClick = false }: Props =
    $props();
  const id = $props.id();

  function toggle(e: MouseEvent) {
    const fromKeyboard = e.detail === 0;
    const before = checked;
    checked = !checked;
    revertOnFailure(onchange?.(checked, fromKeyboard), () => {
      if (checked !== before) checked = before;
    });
    if (blurOnClick && !fromKeyboard) (e.currentTarget as HTMLElement).blur();
  }
</script>

{#snippet control()}
  <button
    type="button"
    role="switch"
    class="switch"
    aria-checked={checked}
    aria-label={title ? undefined : label}
    aria-describedby={description ? `${id}-description` : undefined}
    id="{id}-switch"
    {disabled}
    onclick={toggle}
  >
    <span class="track"><span class="thumb"></span></span>
  </button>
{/snippet}

{#if title}
  <label class="row" class:disabled for="{id}-switch">
    <span class="text">
      <span class="title wrap-anywhere">{title}</span>
      {#if description}<span class="description" id="{id}-description">{description}</span>{/if}
    </span>
    {@render control()}
  </label>
{:else}
  {@render control()}
{/if}

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--sp-3);
    align-items: start;
    cursor: pointer;
  }
  .disabled { cursor: default; color: var(--text-2); }
  .text { display: flex; flex-direction: column; gap: 2px; min-width: 0; padding-block: 10px; }
  .title { font-size: var(--fs-base); line-height: var(--lh-tight); }
  .description { font-size: var(--fs-sm); color: var(--text-2); line-height: var(--lh-body); }

  .switch {
    display: grid;
    place-items: center;
    width: 56px;
    height: var(--control-h);
    flex: none;
    border-radius: var(--r-md);
  }
  .track {
    position: relative;
    width: 52px;
    height: 30px;
    border: 2px solid var(--control);
    border-radius: var(--r-round);
    background: var(--bg);
    transition:
      background-color var(--t-color) linear,
      border-color var(--t-color) linear;
  }
  .thumb {
    position: absolute;
    top: 3px;
    left: 5px;               /* x = 7 from the track edge (with the 2 px border) */
    width: 20px;
    height: 20px;
    border-radius: var(--r-round);
    background: var(--text-2);
    transition:
      transform var(--t-switch) var(--ease-enter),
      background-color var(--t-color) linear;
  }
  [aria-checked='true'] .track { background: var(--ink); border-color: var(--ink); }
  [aria-checked='true'] .thumb { background: var(--on-ink); transform: translateX(22px); }
  .switch:disabled .track { border-color: var(--line); }
  .switch:disabled .thumb { opacity: 0.5; }
</style>
