<script lang="ts">
  // Text field (docs/design.md 8.6): height 44, the error right below the field, a password with a
  // "show" button, a multiline variant (min. 120) and the log (monospace font).
  import Icon from './icon.svelte';

  interface Props {
    value?: string;
    /** Visible label above the field; without it pass `ariaLabel`. */
    label?: string;
    ariaLabel?: string;
    placeholder?: string;
    /** Error message under the field (empty: no error). */
    error?: string;
    description?: string;
    type?: 'text' | 'email' | 'password' | 'search' | 'multiline';
    mono?: boolean;
    disabled?: boolean;
    readonly?: boolean;
    maxlength?: number;
    autocomplete?: HTMLInputElement['autocomplete'];
    oninput?: (value: string) => void;
    onblur?: () => void;
    onenter?: () => void;
    /** Name of the "show password" button (type password). There is no key in docs/texts.md, the screen passes it. */
    showLabel?: string;
  }
  let {
    value = $bindable(''), label, ariaLabel, placeholder, error, description, type = 'text', mono = false,
    disabled = false, readonly = false, maxlength, autocomplete, oninput, onblur, onenter, showLabel,
  }: Props = $props();
  const id = $props.id();
  let passwordVisible = $state(false);
  const describedBy = $derived([error ? `${id}-error` : '', description ? `${id}-description` : ''].filter(Boolean).join(' ') || undefined);
</script>

<div class="field" class:has-error={!!error}>
  {#if label}<label class="label" for={id}>{label}</label>{/if}
  {#if type === 'multiline'}
    <textarea
      {id}
      class="input multiline"
      class:mono
      bind:value={value}
      placeholder={placeholder}
      aria-label={label ? undefined : ariaLabel}
      aria-invalid={error ? true : undefined}
      aria-describedby={describedBy}
      {disabled}
      {readonly}
      {maxlength}
      oninput={() => oninput?.(value)}
      {onblur}
    ></textarea>
  {:else}
    <div class="frame">
      <input
        {id}
        class="input"
        class:mono
        type={type === 'password' && passwordVisible ? 'text' : type}
        bind:value={value}
        placeholder={placeholder}
        aria-label={label ? undefined : ariaLabel}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
        {disabled}
        {readonly}
        {maxlength}
        {autocomplete}
        spellcheck={type === 'text' ? undefined : false}
        oninput={() => oninput?.(value)}
        {onblur}
        onkeydown={(e) => e.key === 'Enter' && onenter?.()}
      />
      {#if type === 'password'}
        <button
          type="button"
          class="show"
          aria-pressed={passwordVisible}
          aria-label={showLabel}
          title={showLabel}
          onclick={() => (passwordVisible = !passwordVisible)}
        >
          <Icon name="eye" />
        </button>
      {/if}
    </div>
  {/if}
  {#if error}<p class="error" id="{id}-error" role="alert">{error}</p>{/if}
  {#if description}<p class="description" id="{id}-description">{description}</p>{/if}
</div>

<style>
  .field { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .label { font-size: var(--fs-md); font-weight: var(--fw-semibold); }
  .frame { position: relative; display: flex; min-width: 0; }
  .input {
    width: 100%;
    min-width: 0;
    height: var(--control-h);
    padding: 0 12px;
    border: 1px solid var(--control);
    border-radius: var(--r-md);
    background: var(--bg);
    color: var(--text);
    font-size: var(--fs-base);
    transition: border-color var(--t-color) linear;
  }
  .input::placeholder { color: var(--text-2); opacity: 1; }
  .input:focus { outline: none; border-color: var(--text); box-shadow: 0 0 0 1px var(--text); }
  .input:disabled { color: var(--text-2); border-color: var(--line); }
  input[type='password'],
  .frame:has(.show) .input { padding-inline-end: var(--control-h); }
  .multiline {
    height: auto;
    min-height: 120px;
    padding: 8px;
    font-size: 0.9375rem;
    line-height: var(--lh-body);
    resize: vertical;
  }
  .mono { font-family: var(--font-mono); font-size: var(--fs-sm); }
  .has-error .input { border-color: var(--danger); }
  .has-error .input:focus { box-shadow: 0 0 0 1px var(--danger); }
  .show {
    position: absolute;
    inset-block: 0;
    inset-inline-end: 0;
    display: grid;
    place-items: center;
    width: var(--control-h);
    color: var(--text-2);
    border-radius: var(--r-md);
  }
  .show[aria-pressed='true'] { color: var(--text); }
  .error { font-size: var(--fs-sm); color: var(--danger); }
  .description { font-size: var(--fs-sm); color: var(--text-2); }
</style>
