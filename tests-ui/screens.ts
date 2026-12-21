// Screens and mock scenarios for the "nothing sticks out" test and the screenshots (npm run test:ui).
// A new screen: add { screen: '<route>', scenarios: [...] }. Routes: src/lib/state.svelte.ts,
// scenarios: SCENARIOS in src/dev/mock.ts.

// An entry may have its own `widths` (friends panel: 720 = the smallest window with the full panel,
// 484 = with the strip); without them - DEFAULT_WIDTHS.
export const DEFAULT_WIDTHS = [420, 740, 1400];
export const WIDTHS = [420, 484, 720, 740, 1400];
export const THEMES = ['light', 'dark'];
export const HEIGHT = 900;
// Other languages (docs/i18n.md): English and the pseudo-language en-XA (longer, accented texts),
// every screen at the narrowest width in the light theme.
export const LANGUAGES = ['en', 'en-XA'];
// Large text (x1.15) at the narrowest width, with the longest texts.
export const LARGE_TEXT = 'en-XA';

// Each screen x scenario x width once (the test stops on a repeat). A scenario may add address
// parameters after "@": 'long@tab=ranking' is the scenario long on the Ranking tab.
export const SCREENS: { screen: string; scenarios: string[]; widths?: number[] }[] = [
  { screen: 'main', scenarios: ['default', 'training', 'no-treadmill', 'signed-out', 'long', 'keyboard', 'pad', 'treadmill', 'dry-run', 'simulator', 'searching', 'retrying', 'bt-off', 'disconnected', 'long-pad', 'keyboard-stop', 'update', 'update-downloading', 'update-failed'] },
  {
    screen: 'settings',
    scenarios: ['default', 'settings', 'settings-treadmill', 'settings-training', 'settings-signed-out', 'settings-long', 'settings-keyboard-stop', 'settings-key-types', 'settings-key-conflict', 'category-language'],
  },
  { screen: 'history', scenarios: ['default', 'empty', 'long'] },
  { screen: 'achievements', scenarios: ['default', 'long', 'empty'] },
  { screen: 'trail', scenarios: ['default', 'long', 'empty'] },
  {
    screen: 'online',
    scenarios: [
      'default', 'long', 'signed-out',
      // the other tabs (src/screens/online-screen.svelte: ?tab=)
      'default@tab=ranking', 'long@tab=ranking', 'long@tab=people', 'default@tab=me', 'long@tab=me',
    ],
  },
  { screen: 'onlinePerson', scenarios: ['default', 'long', 'stranger'] },
  { screen: 'report', scenarios: ['default', 'report-sending', 'report-sent', 'report-email'] },
  { screen: 'log', scenarios: ['default', 'long'] },
  { screen: 'export', scenarios: ['default', 'long'] },
  { screen: 'import', scenarios: ['default', 'long', 'backup-pick'] },
  { screen: 'models', scenarios: ['default', 'long'] },
  { screen: 'wizard', scenarios: ['first-run', 'default'] },
  { screen: 'devices', scenarios: ['treadmill-list', 'default', 'bt-off', 'scanning'] },
  { screen: 'profile', scenarios: ['default', 'long'] },
  { screen: 'profileNew', scenarios: ['default', 'long'] },
  { screen: 'person', scenarios: ['default', 'signed-out', 'long'] },
  { screen: 'session', scenarios: ['default', 'long'] },
  // sign-in forms (src/screens/sign-in-screen.svelte: ?form=)
  { screen: 'account', scenarios: ['signed-out', 'default', 'signed-out@form=register', 'signed-out@form=reset', 'signed-out@form=registered'] },
  { screen: 'gallery', scenarios: ['default', 'long'] },
  // friends panel (0.6.2): full / strip / off, left / right, no account, large text;
  // 0.6.3: strip with the "walking now" dot, the counter and the initial (both sides), nobody walking
  { screen: 'main', widths: [484, 720], scenarios: ['default'] },
  {
    screen: 'main',
    widths: [484, 720, 740, 1400],
    scenarios: [
      'panel-narrow', 'panel-left', 'panel-left-narrow', 'panel-off', 'panel-large', 'panel-no-account', 'panel-long',
      'panel-narrow-long', 'panel-left-narrow-long', 'panel-narrow-nobody',
    ],
  },
  { screen: 'online', widths: [720], scenarios: ['default', 'panel-large'] },
  // error card (the accounts server does not answer) in the tab and in the panel
  { screen: 'online', widths: [420, 720, 1400], scenarios: ['online-error'] },
  { screen: 'settings', widths: [720], scenarios: ['settings', 'panel-large'] },
];

// Separate windows (docs/contract.md 7.2-7.3): page <page>?demo=1&<query>, a fixed-size window
// in the preview with a 16 px margin (--screen=popup / --screen=bubble). Screenshots at scale 2:
// docs/screenshots/<screen>-<scenario>-<theme>.png. Nothing may leave the window rectangle.
export const WINDOWS = [
  {
    screen: 'popup', page: 'popup.html', size: { width: 380, height: 308 },
    scenarios: [{ name: 'default', query: 'scenario=default' }, { name: 'long', query: 'scenario=long' }],
  },
  {
    screen: 'bubble', page: 'bubble.html', size: { width: 56, height: 56 },
    scenarios: [
      { name: 'off', query: 'scenario=default' },
      // Training: 88 × 84 window (circle + the +/level/− column and Stop, window.rs BUBBLE_TRAINING_*)
      { name: 'walk', query: 'scenario=training&level=1', size: { width: 88, height: 84 } },
      { name: 'run', query: 'scenario=training&level=4', size: { width: 88, height: 84 } },
      // outside Training, while the belt runs: Stop under the circle, 56 × 84 window (window.rs BUBBLE_STOP_H)
      { name: 'keyboard', query: 'scenario=keyboard', size: { width: 56, height: 84 } },
      { name: 'belt-moving-off', query: 'scenario=belt-moving', size: { width: 56, height: 84 } },
      { name: 'pad-moving', query: 'scenario=pad', size: { width: 56, height: 84 } },
      { name: 'no-data', query: 'scenario=keyboard&belt=disconnected' },
    ],
  },
];
