// Mock core for working on the interface in a plain browser (npm run dev, test:ui).
// Loaded only outside Tauri (src/lib/api.ts). Pretends to be the core: keeps the state slices, handles
// the commands from docs/contract.md chapter 6, sends wl:* events and telemetry 10 times a second.
//
// Scenarios from the address: ?scenario=<name> (SCENARIOS below) plus single overrides:
//   mode=keyboard|gamepad|treadmill|training   belt=<BeltState>   account=0|1   history=0|1
//   enabled=0|1   theme=light|dark   text=large
//   panel=full|narrow|off   side=left|right (friends panel 0.6.2)
//   level=1..4 (Training level)   demo=1 (popup window: sample notifications in the queue)
//   moving=1 (the belt runs with control off, e.g. from the remote - Stop by the bubble)
// Example: /?scenario=training&screen=main&width=420&theme=light
import type * as K from '../lib/contract';
import type { Backend } from '../lib/api';
import { isTextKey, rarityName, t } from '../lib/texts';
import { num } from '../lib/format';
import { version } from '../../package.json';
import definitionsJson from '../../docs/definitions-v2.json';
import { createMockLanguage } from './mock-language';

// ============================================================================
// Scenarios
// ============================================================================

type BeltState =
  | 'streaming' | 'waiting' | 'none' | 'disconnected' | 'scanning' | 'searching' | 'connecting'
  | 'retrying' | 'bt-off' | 'unsupported' | 'simulator';

interface Scenario {
  mode: K.Direction;
  belt: BeltState;
  enabled: boolean;
  output: K.OutputKind;
  account: boolean;
  history: boolean;
  firstRun: boolean;
  long: boolean;
  /** Keys: a released key stops the belt, hold for 3 s (settings 0.6.1) */
  keyStop: boolean;
  /** toggle key "]" ("ś" in the second layout) and slower "-": they type a character (0.6.6) */
  keyTypes: boolean;
  /** toggle key "E" (run in the "Skyrim" profile) and slower "Up arrow" (walk in Ola's "Minecraft") (0.6.7) */
  keyConflict: boolean;
  /** the belt runs although control is off (remote) */
  moving: boolean;
  /** loading online data ends with a network error */
  onlineError: boolean;
  /** friends panel (0.6.2) and its side; large text */
  panel: 'full' | 'narrow' | 'off';
  side: 'right' | 'left';
  largeText: boolean;
  /** no friend is walking now (collapsed strip without the walking counter) */
  nobodyWalking: boolean;
  /** friends whose description and game name look like HTML (shown as plain text) */
  htmlText: boolean;
  /** a newer version is out: banner on the main screen (0.6.7) */
  update: 'none' | 'available' | 'downloading' | 'failed';
}

const BASE: Scenario = {
  mode: 'keyboard', belt: 'streaming', enabled: false, output: 'keys',
  account: true, history: true, firstRun: false, long: false, keyStop: false, keyTypes: false, keyConflict: false, moving: false,
  panel: 'full', side: 'right', largeText: false, onlineError: false, nobodyWalking: false, htmlText: false, update: 'none',
};

export const SCENARIOS: Record<string, Partial<Scenario>> = {
  default: {},
  keyboard: { mode: 'keyboard', enabled: true },
  pad: { mode: 'gamepad', enabled: true },
  treadmill: { mode: 'treadmill', enabled: true },
  'dry-run': { mode: 'treadmill', output: 'dry', enabled: true },
  training: { mode: 'training', enabled: true },
  'no-treadmill': { belt: 'none' },
  disconnected: { belt: 'disconnected' },
  searching: { belt: 'searching' },
  retrying: { belt: 'retrying' },
  'bt-off': { belt: 'bt-off' },
  simulator: { belt: 'simulator', enabled: true },
  'signed-out': { account: false },
  empty: { account: false, history: false, belt: 'none' },
  'first-run': { firstRun: true, account: false, history: false, belt: 'none' },
  long: { long: true, mode: 'training', enabled: true },
  'long-pad': { long: true, mode: 'gamepad', enabled: true },
  // Settings with every category open (src/screens/settings-screen.svelte: scenario=settings*)
  settings: {},
  'settings-treadmill': { mode: 'treadmill' },
  'settings-training': { mode: 'training' },
  'settings-signed-out': { account: false, belt: 'none' },
  'settings-long': { long: true, mode: 'gamepad' },
  'settings-keyboard-stop': { keyStop: true },
  // toggle and slower keys that type a character: warning under the buttons (0.6.6)
  'settings-key-types': { keyTypes: true },
  // toggle and slower keys on the run or walk key of another game profile (0.6.7)
  'settings-key-conflict': { keyConflict: true },
  // Settings with only the Language category open (0.6.5; settings-screen.svelte: scenario=category-<key>)
  'category-language': {},
  // Keys with "Belt stops" on the main screen; the bubble with a running belt
  'keyboard-stop': { mode: 'keyboard', enabled: true, keyStop: true },
  'belt-moving': { mode: 'keyboard', moving: true },
  // update banner on the main screen: ready to download, in progress, after a failure (0.6.7)
  update: { update: 'available' },
  'update-downloading': { update: 'downloading' },
  'update-failed': { update: 'failed', belt: 'none' },
  stranger: {},
  // Data backup: the file picker closed without a choice, there is a backup from before the import (createMockCore)
  'backup-pick': {},
  // "Choose treadmill" screen: list of found devices from the start and a scan in progress
  'treadmill-list': {},
  scanning: { belt: 'scanning' },
  // friends panel (0.6.2): strip, on the left, off, large text, no account, long names
  'panel-narrow': { panel: 'narrow' },
  'panel-left': { side: 'left' },
  'panel-left-narrow': { side: 'left', panel: 'narrow' },
  'panel-off': { panel: 'off' },
  'panel-large': { largeText: true },
  'panel-no-account': { account: false },
  'panel-long': { long: true, largeText: true },
  // collapsed strip (0.6.3): friends walking now (status dot, counter) and with a hidden level
  // (initial), on both sides; and nobody walking (no counter)
  'panel-narrow-long': { panel: 'narrow', long: true, largeText: true },
  'panel-left-narrow-long': { side: 'left', panel: 'narrow', long: true },
  'panel-narrow-nobody': { panel: 'narrow', nobodyWalking: true },
  'online-error': { onlineError: true },
  'text-html': { htmlText: true },
};

/** Text from another user that must be shown literally (tests-ui/interactions.ts). */
const HTML_TEXT = '<b>x</b><img src=x onerror=alert(1)>';

function readScenario(): Scenario {
  const p = new URLSearchParams(location.search);
  const s: Scenario = { ...BASE, ...(SCENARIOS[p.get('scenario') ?? 'default'] ?? {}) };
  const mode = p.get('mode');
  if (mode === 'keyboard' || mode === 'gamepad' || mode === 'treadmill' || mode === 'training') s.mode = mode;
  const belt = p.get('belt');
  if (belt) s.belt = belt as BeltState;
  for (const field of ['account', 'history', 'enabled', 'moving'] as const) {
    const v = p.get(field);
    if (v !== null) s[field] = v === '1';
  }
  const panel = p.get('panel');
  if (panel === 'full' || panel === 'narrow' || panel === 'off') s.panel = panel;
  const side = p.get('side');
  if (side === 'left' || side === 'right') s.side = side;
  if (p.get('text') === 'large') s.largeText = true;
  return s;
}

// ============================================================================
// Static data (what the core sends in statics)
// ============================================================================

const PALETTE: K.PaletteColor[] = (
  [
    ['Czerwień', 0, '#fa3838', '#e70606'], ['Koral', 10, '#f34523', '#dc2e0c'],
    ['Pomarańcz', 25, '#f96b06', '#bf5305'], ['Morela', 32, '#df8620', '#a56318'],
    ['Banan', 52, '#f9d806', '#847303'], ['Limonka', 80, '#a4ec13', '#587f0a'],
    ['Zieleń', 118, '#26df20', '#178613'], ['Szmaragd', 145, '#19e66f', '#0f8540'],
    ['Mięta', 158, '#8fc2b0', '#2f5d50'], ['Morski', 174, '#13ecd6', '#0b8276'],
    ['Niebo', 196, '#0db5f2', '#097ba5'], ['Błękit', 212, '#2384f3', '#0c6fe1'],
    ['Chaber', 226, '#5c7ff2', '#1346ec'], ['Indygo', 242, '#7c78f0', '#2019e6'],
    ['Fiolet', 258, '#956df3', '#5413ec'], ['Lawenda', 270, '#a16dd5', '#7f39c6'],
    ['Orchidea', 292, '#cf46e5', '#c01fd8'], ['Fuksja', 312, '#f312c6', '#d30bab'],
    ['Róż', 330, '#f42f91', '#df0c75'], ['Malina', 345, '#f0426e', '#e21246'],
  ] as const
).map(([name, hue, dark, light]) => ({ name, hue, dark, light }));

const GLYPHS = [
  ['pad', '\ue7fc'], ['shield', '\uea18'], ['fire', '\uecad'], ['star', '\ue734'],
  ['auto', '\ue804'], ['plane', '\ue709'], ['world', '\ue774'], ['flag', '\ue7c1'],
  ['robot', '\ue99a'], ['brick', '\uea86'], ['sparkles', '\uf4a5'], ['heart', '\ueb51'],
].map(([name, code]) => ({ name, code }));
const PERSON_GLYPH = '\ue805';

interface DefinitionsJson {
  wersja: number;
  xp_za_km: number;
  xp_za_rzadkosc: Record<K.Rarity, number>;
  rzadkosci: K.Rarity[];
  poziomy_xp: number[];
  rangi: Array<{ od_poziomu: number; nazwa: string; opis: string }>;
  zasady: { seria_wolne_dni_na_7: number; min_km_dnia_serii: number };
  osiagniecia: Array<Record<string, string | number>>;
}

function definitions(): K.LevelDefinitions {
  const d = definitionsJson as unknown as DefinitionsJson;
  return {
    version: d.wersja,
    xpPerKm: d.xp_za_km,
    rarityXp: d.xp_za_rzadkosc,
    rarities: d.rzadkosci,
    levelsXp: d.poziomy_xp,
    ranks: d.rangi.map((r) => ({ level: r.od_poziomu, name: r.nazwa, about: r.opis })),
    achievements: d.osiagniecia.map((o) => {
      const { id, typ: kind, rzadkosc: rarity, znak: mark, nazwa: name, klimat: flavor, warunek: condition, ...params } = o;
      return {
        id: String(id), kind: kind as K.AchievementKind, rarity: rarity as K.Rarity, mark: String(mark),
        name: String(name), flavor: String(flavor), condition: String(condition),
        km: kind === 'dystans' ? Number(o.km) : null, params,
      };
    }),
    rules: { restDaysPer7: d.zasady.seria_wolne_dni_na_7, minKmPerStreakDay: d.zasady.min_km_dnia_serii },
  };
}

// ============================================================================
// Helpers
// ============================================================================

/** Repeatable number generator (the same data on every run - stable screenshots). */
function seededRandom(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let x = Math.imul(a ^ (a >>> 15), 1 | a);
    x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

const clone = <T>(v: T): T => (v === undefined ? v : structuredClone(v));
const kmh = (x: number) => num(x, 1);
const now = () => Date.now() / 1000;
const id10 = (r: () => number) => Array.from({ length: 10 }, () => Math.floor(r() * 16).toString(16)).join('');

function keyBinding(name: string, scan: number, vk: number, mods: KeyBindingMods = [], typingWarning = ''): K.KeyBinding {
  const modNames = { ctrl: 'Ctrl', alt: 'Alt', shift: 'Shift', win: 'Win' };
  return { scan, extended: false, name, vk, mods, label: [...mods.map((m) => modNames[m]), name].join('+'), typingWarning, collisionWarning: '' };
}
type KeyBindingMods = K.KeyBinding['mods'];

/** Like the core (input::layout::typing_warning_for): what the key types, then what it changes. */
function typingWarningFor(chars: string[], pace: boolean): string {
  if (!chars.length) return '';
  const [char, other] = chars;
  const typed = !char.trim()
    ? t('key.types-space')
    : other
      ? t('key.types-char-other-layout', { char, other_char: other })
      : t('key.types-char', { char });
  return `${typed} ${t(pace ? 'key.types-speed' : 'key.types-toggle')}`;
}

function cmdError(code: K.ErrorCode, message: string, fields?: Record<string, string>): K.CmdError {
  return fields ? { code, message, fields } : { code, message };
}

// ============================================================================
// Mock
// ============================================================================

export function createMockCore(): Backend {
  const sc = readScenario();
  const p = new URLSearchParams(location.search);
  // language first: texts the mock writes into the state are in the language of the views
  const language = createMockLanguage(p);
  const r = seededRandom(20261126);
  const long = sc.long;

  // ---------------- people and profiles ----------------
  const makeProfile = (name: string, color: K.ColorName, glyph: string, direction: K.Direction): K.GameProfile => ({
    id: id10(r), name, color, iconColor: null, icon: { color, glyph, url: null },
    exe: name === 'Domyślny' ? null : `C:\\Gry\\${name}\\${name.replace(/\W+/g, '')}.exe`,
    online: true,
    summary: { direction, walkSpeed: 1.5, runSpeed: 2.5, padStepCount: long ? 5 : 4, padMaxKmh: 4, trainingMin: 2, trainingMax: 5, standBelow: 1.2 },
  });
  const gameName = long ? 'Gra o bardzo długiej nazwie, czterdzieści' : 'Elden Ring';
  const damianProfiles = [
    makeProfile(gameName, 'Morela', GLYPHS[0].code, sc.mode),
    makeProfile(long ? 'The Elder Scrolls V: Skyrim Special' : 'Skyrim', 'Niebo', GLYPHS[1].code, 'treadmill'),
    makeProfile('Domyślny', 'Mięta', PERSON_GLYPH, 'keyboard'),
    ...(long
      ? [makeProfile('Minecraft', 'Zieleń', GLYPHS[9].code, 'gamepad'), makeProfile('Cyberpunk 2077', 'Fuksja', GLYPHS[10].code, 'training'), makeProfile('Factorio', 'Banan', GLYPHS[8].code, 'keyboard')]
      : []),
  ];
  const makePerson = (name: string, color: K.ColorName, profiles: K.GameProfile[], accountName: string | null): K.Person => ({
    id: id10(r), name, color, activeProfileId: profiles[0].id, profiles, todaySteps: 0,
    hasAccount: accountName !== null, accountName: accountName,
  });
  const persons: K.Person[] = [
    makePerson(long ? 'Damianejro_bardzo_dlugi1' : 'Damian', 'Chaber', damianProfiles, sc.account ? (long ? 'Damianejro_bardzo_dlugi1' : 'Damianejro') : null),
    makePerson('Ola', 'Róż', [makeProfile('Minecraft', 'Zieleń', GLYPHS[9].code, 'keyboard'), makeProfile('Domyślny', 'Mięta', PERSON_GLYPH, 'keyboard')], null),
    ...(long ? [makePerson('Kuba', 'Limonka', [makeProfile('Domyślny', 'Mięta', PERSON_GLYPH, 'keyboard')], null), makePerson('Babcia Zosia', 'Lawenda', [makeProfile('Domyślny', 'Mięta', PERSON_GLYPH, 'keyboard')], null)] : []),
  ];

  const people: K.PeopleView = {
    ready: !sc.firstRun,
    activePersonId: sc.firstRun ? '' : persons[0].id,
    activeProfileId: sc.firstRun ? '' : persons[0].profiles[0].id,
    askAtStart: false,
    people: sc.firstRun ? [] : persons,
  };
  const activePerson = () => people.people.find((o) => o.id === people.activePersonId) ?? null;
  const activeProfile = () => activePerson()?.profiles.find((x) => x.id === people.activeProfileId) ?? null;

  // ---------------- settings ----------------
  const themeParam = p.get('theme');
  const settings: K.Settings = {
    deviceAddress: 'C8:47:8C:12:34:56',
    deviceName: long ? 'KS-ST-X21C' : 'KS-NACH-MXG',
    beltControl: true, quickStop: true,
    toggleKey: sc.keyTypes
      ? keyBinding(']', 0x1b, 0xdd, [], typingWarningFor([']', 'ś'], false))
      : sc.keyConflict ? keyBinding('E', 0x12, 0x45, [], typingWarningFor(['e'], false)) : keyBinding('F8', 0x42, 0x77),
    fasterKey: keyBinding('F7', 0x41, 0x76),
    slowerKey: sc.keyTypes
      ? keyBinding('-', 0x0c, 0xbd, [], typingWarningFor(['-'], true))
      : sc.keyConflict ? keyBinding('Strzałka w górę', 0x48, 0x26) : keyBinding('F6', 0x40, 0x75),
    togglePad: '',
    simulator: sc.belt === 'simulator', record: false, detailedLogs: false,
    theme: themeParam === 'light' || themeParam === 'dark' ? themeParam : 'system',
    largeText: sc.largeText,
    alwaysOnTop: false, floatingButton: false, showPersonSwitch: true, showProfileSwitch: true,
    achievementPopups: true, achievementSound: true,
    // friends panel: ?panel=full|narrow|off, ?side=left|right, ?notify=1
    friendsPanel: sc.panel !== 'off', friendsPanelSide: sc.side,
    friendsPanelCollapsed: sc.panel === 'narrow', friendsNotify: p.get('notify') === '1',
    direction: sc.mode, output: sc.output,
    walkKey: keyBinding('W', 0x11, 0x57), runKey: keyBinding('Shift', 0x2a, 0x10),
    standBelow: 1.2, runOn: 3.4, runOff: 2.8,
    idleSpeed: 1.0, walkSpeed: 1.5, runSpeed: 2.5,
    keyHoldS: sc.keyStop ? 3 : 0, keyIdle: sc.keyStop ? 'stop' : 'slow',
    padSteps: long ? [[0, 1], [25, 1.5], [50, 2.5], [75, 3.5], [100, 4.5]] : [[0, 1], [25, 1.5], [50, 2.5], [100, 4]],
    padIdle: 'stop',
    trainingLevels: long ? [6.5, 8.5, 10.5, 12.5] : [2, 3, 4, 5],
    trainingLevel: 1,
    profileColor: activeProfile()?.color ?? 'Mięta',
    personColor: activePerson()?.color ?? 'Mięta',
  };
  // Walk and run keys of profiles other than the active one (the core reads them from osoby.json); the rest: W and Shift
  const profileKeys: Record<string, [string, string]> = { Skyrim: ['W', 'E'], 'Ola/Minecraft': ['Strzałka w górę', 'Shift'] };
  /** Like the core (input::collisions::collision_warning): other hotkeys and profiles on the same key. */
  function collisionWarningFor(which: 'toggle' | 'faster' | 'slower'): string {
    const hotkeys = { toggle: settings.toggleKey, faster: settings.fasterKey, slower: settings.slowerKey };
    const k = hotkeys[which];
    const covers = (a: K.KeyBinding, b: K.KeyBinding) => a.mods.every((m) => b.mods.includes(m));
    const parts = (['toggle', 'faster', 'slower'] as const)
      .filter((other) => other !== which && hotkeys[other].name === k.name && (covers(k, hotkeys[other]) || covers(hotkeys[other], k)))
      .map((role) => t('key.collides-hotkey', { role }));
    const walkProfiles: string[] = [];
    const runProfiles: string[] = [];
    const ordered = [...people.people].sort((a, b) => Number(b.id === people.activePersonId) - Number(a.id === people.activePersonId));
    for (const o of ordered) {
      const mine = o.id === people.activePersonId;
      for (const pr of o.profiles) {
        const [w, r] = mine && pr.id === people.activeProfileId
          ? [settings.walkKey.name, settings.runKey.name]
          : profileKeys[mine ? pr.name : `${o.name}/${pr.name}`] ?? ['W', 'Shift'];
        const label = mine ? t('key.collides-profile', { profile: pr.name }) : t('key.collides-profile-person', { profile: pr.name, person: o.name });
        if (w === k.name && !walkProfiles.includes(label)) walkProfiles.push(label);
        if (r === k.name && !runProfiles.includes(label)) runProfiles.push(label);
      }
    }
    if (walkProfiles.length) parts.push(t('key.collides-walk', { count: walkProfiles.length, profiles: walkProfiles.join(', ') }));
    if (runProfiles.length) parts.push(t('key.collides-run', { count: runProfiles.length, profiles: runProfiles.join(', ') }));
    return parts.length ? [...parts, t('key.collides-effect')].join(' ') : '';
  }
  const updateCollisions = () => {
    settings.toggleKey.collisionWarning = collisionWarningFor('toggle');
    settings.fasterKey.collisionWarning = collisionWarningFor('faster');
    settings.slowerKey.collisionWarning = collisionWarningFor('slower');
  };
  updateCollisions();

  // ?level=1..4 - Training level at start (e.g. preview of the bubble in the run color)
  const startLevel = Number(p.get('level'));
  if (startLevel >= 1 && startLevel <= 4) settings.trainingLevel = (startLevel - 1) as 0 | 1 | 2 | 3;

  // ---------------- treadmill ----------------
  const model = long ? 'WalkingPad X21 (KS-ST-X21C)' : 'KingSmith X21';
  const caps: K.Capabilities = {
    speedMin: 0.5, speedMax: 6, speedStep: 0.1, startSpeed: 1, startDelayS: 3,
    acksCommands: true, pause: false, steps: true, incline: null,
    telemetryS: 0.5, minCommandGapS: 0.3, control: true,
  };
  let beltState: BeltState = sc.belt;
  const device: K.DeviceView = {
    link: 'idle', linkText: '', status: null as unknown as K.LinkStatus, device: null, caps,
    remembered: true, label: '', scanning: false, scanText: '', devices: [], bluetoothOff: false,
    diagnostics: { running: false, text: '' },
  };

  function updateDevice() {
    const s = beltState;
    const link: Record<BeltState, K.Link> = {
      streaming: 'streaming', waiting: 'streaming', none: 'idle', disconnected: 'idle', scanning: 'searching',
      searching: 'searching', connecting: 'connecting', retrying: 'retrying', 'bt-off': 'bluetoothOff',
      unsupported: 'unsupported', simulator: 'streaming',
    };
    device.link = link[s];
    device.remembered = s !== 'none' && s !== 'scanning' && s !== 'simulator';
    device.bluetoothOff = s === 'bt-off';
    device.scanning = s === 'scanning';
    device.device = s === 'streaming' || s === 'waiting'
      ? { model, driver: 'kingsmith', profile: 'kingsmith-x21', name: settings.deviceName, firmware: '1.2.7', simulated: false }
      : s === 'simulator' ? { model: t('settings.treadmill.simulator'), driver: 'symulator', profile: '', name: '', firmware: '', simulated: true } : null;
    device.linkText = s === 'retrying' ? t('ble.reason.timeout') : s === 'streaming' ? t('main.status.connected.subtitle', { min_kmh: kmh(caps.speedMin), max_kmh: kmh(caps.speedMax) }) : '';
    const beltRange = { min_kmh: kmh(caps.speedMin), max_kmh: kmh(caps.speedMax) };
    const textFor = (k: string, values: Record<string, string>) => (isTextKey(k) ? t(k, values) : '');
    const st = (tone: K.Tone, busy: boolean, key: string, action: K.StatusAction, primary: boolean, values: Record<string, string> = {}): K.LinkStatus => ({
      tone, busy, action, primary,
      title: textFor(`main.status.${key}.title`, values),
      sub: textFor(`main.status.${key}.subtitle`, values),
      actionLabel: textFor(`main.status.${key}.action`, values),
    });
    const withModel = { model, ...beltRange };
    const statuses: Record<BeltState, () => K.LinkStatus> = {
      streaming: () => st('accent', false, 'connected', 'disconnect', false, withModel),
      waiting: () => ({ ...st('run', true, 'waiting', 'disconnect', false, withModel), actionLabel: t('main.status.connected.action') }),
      none: () => st('muted', false, 'none', 'scan', true),
      disconnected: () => st('muted', false, 'disconnected', 'retry', true, withModel),
      scanning: () => st('accent', true, 'scanning', 'cancel', false),
      searching: () => st('accent', true, 'searching', 'cancel', false, withModel),
      connecting: () => st('accent', true, 'connecting', 'cancel', false, withModel),
      retrying: () => ({ ...st('run', true, 'retrying', 'disconnect', false), sub: t('ble.reason.timeout'), actionLabel: t('main.status.retrying.action') }),
      'bt-off': () => st('danger', false, 'bt-off', 'retry', true),
      unsupported: () => st('danger', false, 'unsupported', 'scan', true),
      simulator: () => st('accent', false, 'simulator', 'simulatorOff', false, { faster_key: settings.fasterKey.label, slower_key: settings.slowerKey.label }),
    };
    device.status = statuses[s]();
    device.label = s === 'simulator'
      ? t('settings.treadmill.simulator-about', beltRange)
      : device.remembered
        ? t('settings.treadmill.about', { ...withModel, seconds: caps.startDelayS, bt_version: '1.2.7' })
        : t('settings.treadmill.none');
    settings.simulator = s === 'simulator';
  }
  updateDevice();
  if (p.get('scenario') === 'treadmill-list') {
    device.devices = [
      { address: 'C8:47:8C:12:34:56', name: settings.deviceName, rssi: -58, treadmill: true, model },
      { address: 'D1:22:33:44:55:66', name: 'URTM051', rssi: -71, treadmill: true, model: 'Urevo SpaceWalk 5L' },
      { address: 'E2:22:33:44:55:77', name: 'FS-BT-T4-WALKINGPAD-PRO-2024', rssi: -79, treadmill: true, model: 'FS-BT-T4-WALKINGPAD-PRO-2024' },
      { address: 'A0:11:22:33:44:55', name: 'Mi Band 7', rssi: -80, treadmill: false, model: 'Mi Band 7' },
      { address: 'A0:11:22:33:44:57', name: 'Słuchawki_Bluetooth_o_bardzo_długiej_nazwie_bez_spacji', rssi: -66, treadmill: false, model: '' },
      { address: 'A0:11:22:33:44:56', name: '', rssi: -88, treadmill: false, model: '' },
    ];
    device.scanText = t('treadmill.list.found', { count: 3, total: 3 });
  }
  if (device.scanning) device.scanText = t('treadmill.list.searching');

  // ---------------- control ----------------
  const control: K.ControlView = {
    enabled: sc.enabled && !sc.firstRun, direction: settings.direction, setsSpeed: false, hint: '', subtitle: '',
    toggleLabel: '', walkName: '', runName: '', padButtonLabel: '', padCapturing: false, keyCapturing: null,
    beltCommands: true,
  };

  function updateControl() {
    const d = settings.direction;
    const values = {
      walk_key: settings.walkKey.name, run_key: settings.runKey.name,
      faster_key: settings.fasterKey.label, slower_key: settings.slowerKey.label,
    };
    control.direction = d;
    control.setsSpeed = d !== 'treadmill';
    control.toggleLabel = settings.toggleKey.label;
    control.walkName = settings.walkKey.name;
    control.runName = settings.runKey.name;
    control.beltCommands = beltState === 'streaming' || beltState === 'simulator';
    control.hint =
      d === 'treadmill'
        ? t(settings.output === 'dry' ? 'main.hint.walking-trial' : 'main.hint.walking', values)
        : d === 'keyboard' ? t(settings.keyIdle === 'stop' ? 'main.hint.keys-stop' : 'main.hint.keys', values)
          : d === 'gamepad' ? t('main.hint.pad', values) : t('main.hint.training', values);
    let about = t(settings.beltControl ? 'main.control.about.belt' : 'main.control.about.without-belt');
    if (control.padButtonLabel) about = t('main.control.about.with-pad', { description: about, pad_button: control.padButtonLabel });
    const modeKey = { treadmill: 'walking', keyboard: 'keys', gamepad: 'pad', training: 'training' } as const;
    control.subtitle = t(`main.control.about.${modeKey[d]}`, { description: about, ...values });
    const pr = activeProfile();
    if (pr) pr.summary.direction = d;
  }
  updateControl();

  // ---------------- history ----------------
  const todayStart = new Date();
  todayStart.setHours(0, 0, 0, 0);
  const sessions: K.SessionDetail[] = [];
  if (sc.history) {
    for (const o of persons) {
      const days = o === persons[0] ? 18 : 9;
      for (let day = days; day >= 0; day--) {
        const count = r() < 0.25 ? 0 : 1 + Math.floor(r() * 2);
        for (let i = 0; i < count; i++) {
          const hour = 7 + Math.floor(r() * 14);
          const start = todayStart.getTime() / 1000 - day * 86400 + hour * 3600 + Math.floor(r() * 50) * 60;
          if (start > now() - 600) continue;
          const activeS = (15 + Math.floor(r() * 55)) * 60;
          const v = 2.4 + r() * 2.2;
          const pr = o.profiles[Math.floor(r() * o.profiles.length)];
          const simulated = r() < 0.08;
          const cadence = 85 + r() * 30;
          sessions.push({
            id: id10(r), start, end: start + activeS + 120, personId: o.id, personName: o.name,
            profileId: pr.id, profileName: pr.name, steps: Math.round((activeS / 60) * cadence),
            distanceKm: (v * activeS) / 3600, activeS, avgKmh: v,
            source: simulated ? 'symulator' : 'bieznia', mode: pr.summary.direction === 'training' ? 'trening' : 'gra',
            icon: clone(pr.icon),
            online: o.hasAccount && !simulated ? { hidden: r() < 0.1, sent: r() < 0.85, rejected: null } : null,
            cadence: cadence, wholeS: activeS + 120, deviceModel: simulated ? t('settings.treadmill.simulator') : model,
            driver: simulated ? 'symulator' : 'kingsmith', firmware: simulated ? '' : '1.2.7', appVersion: '0.6.0',
            tzOffsetMin: -todayStart.getTimezoneOffset(), linked: o.hasAccount,
          });
        }
      }
    }
    sessions.sort((a, b) => b.start - a.start);
    const rejected = sessions.find((s) => s.online);
    if (rejected?.online) rejected.online = { hidden: false, sent: false, rejected: 'Sesja nachodzi na inną sesję z tego samego czasu.' };
  }
  let historyVersion = 1;
  const history: K.HistoryStamp = { available: true, stamp: '' };
  function updateToday() {
    for (const o of people.people) {
      o.todaySteps = sessions.filter((s) => s.personId === o.id && s.start >= todayStart.getTime() / 1000).reduce((a, s) => a + s.steps, 0);
    }
    history.stamp = `${historyVersion}-${todayStart.toISOString().slice(0, 10)}-${people.activePersonId}`;
  }
  updateToday();

  function totals(list: K.SessionRow[]): K.Totals {
    const steps = list.reduce((a, s) => a + s.steps, 0);
    const distanceKm = list.reduce((a, s) => a + s.distanceKm, 0);
    const activeS = list.reduce((a, s) => a + s.activeS, 0);
    return { steps, distanceKm, activeS, avgKmh: activeS > 0 ? distanceKm / (activeS / 3600) : 0 };
  }

  function historyQuery(q: K.HistoryQuery): K.HistoryView {
    const many = people.people.length > 1;
    const everyone = many && q.scope === 'all';
    const day0 = todayStart.getTime() / 1000;
    // calendar periods as in the core (0.6.2): week from Monday, month from the 1st
    const week0 = day0 - ((todayStart.getDay() + 6) % 7) * 86400;
    const month0 = new Date(todayStart.getFullYear(), todayStart.getMonth(), 1).getTime() / 1000;
    const daysInMonth = new Date(todayStart.getFullYear(), todayStart.getMonth() + 1, 0).getDate();
    const from = { day: day0, week: week0, month: month0, all: 0 }[q.range];
    const list = sessions.filter((s) => s.start >= from && (everyone || s.personId === people.activePersonId));
    const groupKey = everyone ? 'person' : 'profile';
    const groupName = (s: K.SessionRow) => (everyone ? s.personName : s.profileName);
    const groupColors = new Map<string, string>();
    for (const o of people.people) {
      if (everyone) groupColors.set(o.name, PALETTE.find((k) => k.name === o.color)!.dark);
      else for (const pr of o.profiles) groupColors.set(pr.name, PALETTE.find((k) => k.name === pr.color)!.dark);
    }
    const hourly = q.range === 'day';
    const barCount = hourly ? 24 : q.range === 'week' ? 7 : q.range === 'month' ? daysInMonth : 30;
    const start0 = q.range === 'week' ? week0 : q.range === 'month' ? month0 : day0 - 29 * 86400;
    const bars: K.HistoryChart['bars'] = [];
    for (let i = 0; i < barCount; i++) {
      const barStart = hourly ? day0 + i * 3600 : start0 + i * 86400;
      const barEnd = barStart + (hourly ? 3600 : 86400);
      const parts = new Map<string, number>();
      for (const s of list) if (s.start >= barStart && s.start < barEnd) parts.set(groupName(s), (parts.get(groupName(s)) ?? 0) + s.steps);
      const date = new Date(barStart * 1000);
      bars.push({
        label: hourly
          ? String(i).padStart(2, '0')
          : `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`,
        weekday: hourly ? null : (date.getDay() + 6) % 7,
        parts: [...parts].map(([name, steps]) => ({ name, steps })).sort((a, b) => b.steps - a.steps),
      });
    }
    const total = totals(list);
    const byGroup = new Map<string, K.SessionRow[]>();
    for (const s of list) byGroup.set(groupName(s), [...(byGroup.get(groupName(s)) ?? []), s]);
    const groups: K.HistoryGroup[] = [...byGroup].map(([name, l]) => {
      const tot = totals(l);
      const o = people.people.find((x) => x.name === name);
      const pr = people.people.flatMap((x) => x.profiles).find((x) => x.name === name);
      return {
        name, totals: tot, share: total.steps ? tot.steps / total.steps : 0, color: groupColors.get(name) ?? '#8fc2b0',
        icon: !everyone && pr ? clone(pr.icon) : null, avatarColor: everyone && o ? o.color : null,
      };
    }).sort((a, b) => b.totals.steps - a.totals.steps);
    const legend = groups.slice(0, 6).map((g) => g.name).sort();
    const recent = list.slice(0, 8).map(({ cadence: _c, wholeS: _w, deviceModel: _d, driver: _dr, firmware: _f, appVersion: _a, tzOffsetMin: _t, linked: _l, ...w }) => w);
    return {
      query: q, stamp: history.stamp, many, everyone, totals: total,
      chart: { hourly, bars, colors: Object.fromEntries(groupColors), legend, empty: list.length === 0 },
      groupKey, groups, recent, online: people.people.some((o) => o.hasAccount),
    };
  }

  // ---------------- levels ----------------
  const defs = definitions();
  const achievementById = (id: string) => defs.achievements.find((a) => a.id === id)!;
  function computeLevels(): K.LevelsView | null {
    const o = activePerson();
    if (!o) return null;
    const ownSessions = sessions.filter((s) => s.personId === o.id && s.source === 'bieznia');
    const km = (sc.history && o === people.people[0] ? (long ? 1234.5 : 212) : 0) + ownSessions.reduce((a, s) => a + s.distanceKm, 0);
    const rr = seededRandom(7);
    const progress: K.AchievementProgress[] = defs.achievements.map((a, i) => {
      let target = Number(a.params.km ?? a.params.kroki ?? a.params.dni ?? a.params.gier ?? a.params.ile ?? 1);
      if (a.kind === 'dystans') target = a.km ?? 1;
      const current = a.kind === 'dystans' ? Math.min(km, target) : km > 0 ? Math.min(target, Math.round(target * rr() * 1.3 * 10) / 10) : 0;
      const earned = current >= target && km > 0;
      return {
        id: a.id, current, target, fraction: earned ? 1 : target ? current / target : 0,
        earnedAt: earned ? now() - (defs.achievements.length - i) * 3 * 86400 * rr() : null,
      };
    });
    const xp = Math.round(km * defs.xpPerKm) + progress.filter((x) => x.earnedAt !== null).reduce((a, x) => a + defs.rarityXp[achievementById(x.id).rarity], 0);
    let level = 1;
    while (level < defs.levelsXp.length && defs.levelsXp[level] <= xp) level++;
    const floor = defs.levelsXp[level - 1];
    const ceiling = defs.levelsXp[level] ?? floor;
    const rank = [...defs.ranks].reverse().find((x) => x.level <= level) ?? defs.ranks[0];
    const nextRank = defs.ranks.find((x) => x.level > level) ?? null;
    return {
      personId: o.id, km, xp, level, maxLevel: defs.levelsXp.length,
      levelFloorXp: floor, levelCeilingXp: ceiling, levelFraction: ceiling > floor ? (xp - floor) / (ceiling - floor) : 1,
      kmToNextLevel: Math.max(0, (ceiling - xp) / defs.xpPerKm), rank, nextRank,
      earnedCount: progress.filter((x) => x.earnedAt !== null).length, total: progress.length, progress,
    };
  }
  let levels = computeLevels();

  // ---------------- account and online data ----------------
  const nickname = persons[0].accountName ?? '';
  const account: K.AccountView = {
    enabled: true, personId: people.activePersonId, loggedIn: sc.account && !sc.firstRun, userId: sc.account ? 'u-damianejro' : '',
    name: sc.account ? nickname : '', email: sc.account ? 'damianejro@przyklad.pl' : '', verified: true, upload: true,
    visibility: 'znajomi', live: true, liveStatus: 'wszystko', description: '',
    profileVisibility: 'znajomi', gamesVisibility: 'znajomi',
    terms: '2026-11-01', termsCurrent: long ? '2026-11-20' : '2026-11-01', termsOutdated: long,
    gamesAllowed: true, remember: true, termsUrl: 'https://damnit.com.pl/bieznia/regulamin',
    busy: [], message: '', verifyPolling: false, pendingUploads: 2,
  };
  const periodTotals = (k: number): K.PeriodTotals => ({ steps: k, distanceKm: k / 1350, activeS: k * 0.55, sessions: Math.max(1, Math.round(k / 6000)) });
  // level from XP as in the core (definitions: threshold of every level)
  const levelFromXp = (xp: number) => {
    let n = 1;
    while (n < defs.levelsXp.length && defs.levelsXp[n] <= xp) n++;
    return n;
  };
  const liveState = (kmh: number, minutes: number, mode: K.SessionMode | null, game: string | null, km: number | null): K.LiveState => ({
    kmh, steps: Math.round(minutes * 95), activeS: minutes * 60, since: now() - minutes * 60, distanceKm: km, mode, game,
  });
  const friend = (id: string, name: string, xp: number | null, live: K.LiveState | null, week: number, description: string | null = null, today: number | null = null): K.Friend => ({
    id, name, level: xp === null ? null : levelFromXp(xp), xp, description, live, week: periodTotals(week),
    today: today === null ? null : periodTotals(today),
  });
  // friends panel 0.6.2: walking with a game, in Training and with a hidden game ("In game"), description, hidden level
  const friends: K.Friend[] = [
    friend('u-ola', 'OlaBiega', 50290, liveState(3.4, 27, 'gra', long ? 'The Elder Scrolls V: Skyrim Special Edit' : 'World of Warcraft', 1.52), 31240, null, 2140),
    // hidden level: the server does not send it (nor XP) without that person's consent
    friend('u-kuba', 'KubaWędrowiec', null, liveState(4.2, 34, 'trening', null, 2.36), 18420),
    friend('u-wera', 'WeraNaBieżni', 158400, liveState(5.1, 48, 'gra', null, 4.05), 68400),
    friend('u-marta', 'Marta_z_Gór', 117900, null, 52310, long ? 'Opis_bez_spacji_na_czterdziesci_znakow_x' : 'Do Mordoru i z powrotem', 6200),
    // already walked today (steps today and this week), the description does not cover the result
    friend('u-tomek', long ? 'Tomasz_o_dlugim_nicku24' : 'Tomek', 4100, null, long ? 1234567 : 4120, null, long ? 123456 : 3200),
    // hidden level and not walking: the collapsed strip shows the initial of the name
    friend('u-ela', long ? 'Żaneta_Wędrowna_z_Gór_24' : 'ela_spaceruje', null, null, 9100),
    // walking with the game name and description, and not walking with the description
    ...(sc.htmlText
      ? [friend('u-html', 'Tekst_HTML', 20300, liveState(3.1, 12, 'gra', HTML_TEXT, 0.62), 12400, HTML_TEXT), friend('u-html-opis', 'Opis_HTML', 15200, null, 8300, HTML_TEXT)]
      : []),
  ].map((f) => (sc.nobodyWalking ? { ...f, live: null } : f));
  const ranking = (scope: K.RankingScope): { scope: K.RankingScope; rows: K.RankingRow[] } => {
    const factor = { tydzien: 1, miesiac: 4.2, razem: 26, poziom: 1 }[scope];
    const rows = [
      ...friends.map((f) => ({ id: f.id, name: f.name, me: false, level: f.level, steps: Math.round(f.week.steps * factor), distanceKm: f.week.distanceKm * factor })),
      { id: account.userId, name: nickname, me: true, level: levels?.level ?? 1, steps: Math.round(41230 * factor), distanceKm: 30.5 * factor },
      { id: 'u-ania', name: 'AniaNaBieżni', me: false, level: 31, steps: Math.round(68400 * factor), distanceKm: 50.7 * factor },
      { id: 'u-rekord', name: 'Rekordzista', me: false, level: long ? 100 : 41, steps: long ? 12345678 : Math.round(90210 * factor), distanceKm: long ? 1234.5 : 66.8 * factor },
    ];
    const sortKey = scope === 'poziom' ? (w: (typeof rows)[number]) => (w.level ?? 0) * 1e9 + w.distanceKm : (w: (typeof rows)[number]) => w.steps;
    return { scope, rows: rows.sort((a, b) => sortKey(b) - sortKey(a)).map((w, i) => ({ place: i + 1, ...w })) };
  };
  const emptyOnline = (): K.OnlineView => ({
    personId: people.activePersonId, loading: [], stats: null, friends: null, invitations: null, ranking: null,
    people: null, peopleQuery: { search: '', page: 1 }, person: null, regCode: null, achievementStats: null,
  });
  const online: K.OnlineView = emptyOnline();
  if (account.loggedIn) {
    online.stats = {
      ...periodTotals(41230),
      games: [
        { game: gameName, gameId: 'g1', steps: 28100, distanceKm: 20.8, activeS: 14400 },
        { game: 'Skyrim', gameId: 'g2', steps: 9800, distanceKm: 7.3, activeS: 5400 },
        { game: '', gameId: null, steps: 3330, distanceKm: 2.4, activeS: 1900 },
      ],
    };
    online.friends = friends;
    online.invitations = {
      incoming: [
        { id: 'z1', person: { id: 'u-ewa', name: 'EwaKroczy' }, createdAt: now() - 7200 },
        ...(long ? [{ id: 'z2', person: { id: 'u-x', name: 'Zaproszenie_dlugie_nick' }, createdAt: now() - 86400 }, { id: 'z3', person: { id: 'u-y', name: 'Trzeci' }, createdAt: null }] : []),
      ],
      sent: [{ id: 'z9', person: { id: 'u-piotr', name: 'Piotr' }, createdAt: now() - 3 * 86400 }],
    };
    online.ranking = ranking('tydzien');
  }

  // ---------------- other slices ----------------
  const app: K.AppInfo = {
    version, title: `WalkLevel ${version} by damnit.com.pl`, installed: false, dataDir: 'C:\\Users\\Gracz\\AppData\\Local\\Bieznia',
    firstRun: sc.firstRun, legacy02: false, updatedFrom: null, latestBackup: null,
    accountsEnabled: true, reportEndpoint: true, windowFocused: true,
  };
  // longest variant of Settings > Data and backup: with the "Restore data from before…" button
  if (long) app.latestBackup = 'przed-importem-20261126-120000';
  const backupPick = p.get('scenario') === 'backup-pick';
  if (backupPick) app.latestBackup = 'przed-importem-20261120-180000';
  const newVersion = '0.7.0';
  const update: K.UpdateView = {
    available: long || sc.update !== 'none' ? newVersion : null,
    busy: sc.update === 'downloading',
    status:
      sc.update === 'downloading' ? t('update.downloading', { new_version: newVersion, percent: 45 })
      : sc.update === 'failed' ? t('update.reason.signature-invalid')
      : '',
    installing: false,
  };
  const report: K.ReportView = { busy: false, status: '', lastFile: null, sentNumber: null };
  const modelItem = (id: string, name: string, driver: K.DriverId, match: string[], extra: Partial<K.ModelItem> = {}): K.ModelItem => ({
    id, name, driver, driverName: driver === 'ftms' ? t('models.kind.ftms') : t('models.kind.kingsmith'), match, caps: clone(caps),
    generic: false, mine: false, source: 'builtin', removable: false, ...extra,
  });
  const models: K.ModelsView = {
    items: [
      modelItem('kingsmith-x21', 'KingSmith X21', 'kingsmith', ['KS-NACH-MXG', 'KS-ST-X21C'], { mine: true }),
      modelItem('walkingpad', 'WalkingPad', 'kingsmith', ['KS-'], { generic: true }),
      modelItem('urevo-5l', 'Urevo SpaceWalk 5L', 'ftms', ['URTM051']),
      modelItem('moja', 'Moja bieżnia z pliku', 'ftms', ['MOJA-'], { source: 'extra', removable: true }),
    ],
    busy: false, status: '',
  };
  // the belt runs with control off (scenario "belt-moving") until the first Stop
  let movingByRemote = sc.moving;
  const movingAtStart = (beltState === 'streaming' || beltState === 'simulator') && (control.enabled || movingByRemote);
  const bubble: K.BubbleView = {
    visible: false, enabled: control.enabled, theme: settings.theme, accent: settings.profileColor,
    training: settings.direction === 'training',
    stop: settings.direction !== 'training' && movingAtStart && caps.control,
    trainingLevel: settings.trainingLevel,
    fasterLabel: settings.fasterKey.label, slowerLabel: settings.slowerKey.label,
  };
  const logLines: string[] = [];
  const log = (text: string) => {
    const d = new Date();
    const line = `${d.toTimeString().slice(0, 8)}  ${text}`;
    logLines.push(line);
    if (logLines.length > 500) logLines.shift();
    emit('wl:log', line);
  };
  for (let i = 0; i < 24; i++) logLines.push(`0${8 + Math.floor(i / 6)}:${String(10 + i * 2).padStart(2, '0')}:0${i % 10}  bieznia.ble: odczyt prędkości ${num(2 + (i % 5) * 0.3, 1)} km/h, kroki ${1200 + i * 37}`);

  // Log: times of the sample lines as HH:MM:SS (the loop above gives "010:34:02"),
  // long lines without spaces (scenario "long") and new live lines every 2.5 s
  logLines.forEach((l, i) => (logLines[i] = l.replace(/^0(\d\d:)/, '$1')));
  if (long) {
    logLines.push('09:59:58  bieznia.zgloszenia: zapisano paczkę C:\\Users\\Gracz\\AppData\\Local\\Bieznia\\dane\\zgloszenia\\zgloszenie-20261126-095958-bardzo-dlugi-plik.zip');
    logLines.push(`09:59:59  bieznia.ble: ${'0123456789abcdef'.repeat(8)}`);
  }
  setInterval(() => {
    if (beltState === 'streaming' || beltState === 'simulator') log(`bieznia.ble: odczyt prędkości ${num(Math.max(0, speed), 1)} km/h, kroki ${Math.floor(totalSteps)}`);
  }, 2500);

  const slices = (): K.SliceMap => ({
    app, settings, people, device, control, levels, history, account, online, update, report, models, bubble,
    language: language.view,
  });

  // ---------------- events ----------------
  const listeners = new Map<string, Set<(payload: unknown) => void>>();
  let rev = 1;
  function emit(event: string, payload: unknown) {
    for (const f of listeners.get(event) ?? []) f(clone(payload));
  }
  function send(...names: K.SliceName[]) {
    for (const slice of names) {
      rev++;
      emit('wl:state', { rev, slice, value: slices()[slice] });
    }
  }
  const toast = (text: string, kind: K.Toast['kind'] = 'info') => {
    emit('wl:toast', { text, kind });
    log(text);
  };
  const later = (ms: number, f: () => void) => setTimeout(f, ms);

  function personChanged() {
    const o = activePerson();
    settings.personColor = o?.color ?? 'Mięta';
    settings.profileColor = activeProfile()?.color ?? 'Mięta';
    bubble.accent = settings.profileColor;
    bubble.training = settings.direction === 'training';
    account.personId = people.activePersonId;
    account.loggedIn = !!o?.hasAccount;
    account.name = o?.accountName ?? '';
    Object.assign(online, emptyOnline());
    levels = computeLevels();
    updateToday();
    updateControl();
    send('people', 'settings', 'control', 'levels', 'history', 'account', 'online', 'bubble');
  }

  // ---------------- telemetry ----------------
  let totalSteps = 0;
  let distance = 0;
  let movingS = 0;
  let speed = 0;
  let tMs = 0;
  setInterval(() => {
    tMs += 100;
    const live = beltState === 'streaming' || beltState === 'simulator';
    const s = settings;
    const phase = Math.floor(tMs / 4000) % 3;
    let targetKmh = 0;
    let mode: K.GaugeMode = 'idle';
    let active = -1;
    let caption = t('main.gauge.disabled', { toggle_key: s.toggleKey.label });
    const beltText = (v: number) => t('main.gauge.belt-kmh', { kmh: kmh(v) });
    if (control.enabled) {
      if (s.direction === 'keyboard') {
        const stops = s.keyIdle === 'stop';
        targetKmh = [stops ? 0 : s.idleSpeed, s.walkSpeed, s.runSpeed][phase];
        active = phase;
        mode = (['idle', 'walk', 'run'] as const)[phase];
        const noneKey = stops ? 'main.gauge.keys.stopped' : 'main.gauge.keys.none';
        caption = t(([noneKey, 'main.gauge.keys.walk', 'main.gauge.keys.run'] as const)[phase], { kmh: kmh(targetKmh), walk_key: s.walkKey.name, run_key: s.runKey.name });
      } else if (s.direction === 'training') {
        targetKmh = s.trainingLevels[s.trainingLevel];
        active = s.trainingLevel;
        mode = s.trainingLevel < 2 ? 'walk' : 'run';
        caption = t('main.gauge.training', { level: s.trainingLevel + 1, kmh: kmh(targetKmh) });
      } else if (s.direction === 'gamepad') {
        const step = phase === 0 ? 0 : phase === 1 ? 2 : s.padSteps.length - 1;
        targetKmh = s.padSteps[step][1];
        active = step;
        mode = step === 0 ? 'idle' : step === s.padSteps.length - 1 ? 'run' : 'walk';
        caption = t('main.gauge.pad.state', { percent: s.padSteps[step][0], gear: step, belt: step === 0 && s.padIdle === 'stop' ? t('main.gauge.belt-stopped') : beltText(targetKmh) });
      } else {
        targetKmh = 2.2 + Math.sin(tMs / 3000) * 1.6;
        active = targetKmh < s.standBelow ? 0 : targetKmh < s.runOn ? 1 : 2;
        mode = (['idle', 'walk', 'run'] as const)[active];
        const dryRun = s.output === 'dry';
        caption = active === 0 ? t('main.gauge.walking.standing')
          : dryRun ? t('main.gauge.walking.trial')
            : t(active === 1 ? 'main.gauge.walking.walk' : 'main.gauge.walking.run', { walk_key: s.walkKey.name, run_key: s.runKey.name });
      }
    }
    if (!control.enabled && movingByRemote) targetKmh = s.idleSpeed;
    if (!live) {
      targetKmh = 0;
      mode = 'offline';
      if (s.direction === 'treadmill' && control.enabled) caption = t('main.gauge.no-data');
    }
    speed += (targetKmh - speed) * 0.25;
    if (speed < 0.05) speed = targetKmh === 0 ? 0 : speed;
    const dt = 0.1;
    if (speed > 0.3) {
      movingS += dt;
      distance += (speed * dt) / 3600;
      totalSteps += (speed * 28 * dt) / 60;
    }
    const tel: K.Telemetry = {
      tMs, speedKmh: speed, live, enabled: control.enabled, mode, active, caption,
      steps: live ? Math.floor(totalSteps) : null, cadence: live && speed > 0.3 ? Math.round(speed * 28) : null,
      distanceKm: distance, activeS: movingS, beltTargetKmh: control.enabled && control.setsSpeed ? targetKmh : null,
      pad: s.direction === 'gamepad'
        ? { name: 'DualSense (Bluetooth)', deflection: s.padSteps[Math.max(0, active)][0] / 100, step: Math.max(0, active), statusText: `DualSense: wychylenie ${s.padSteps[Math.max(0, active)][0]}%, stopień ${Math.max(0, active)}.` }
        : null,
    };
    emit('wl:telemetry', tel);
    // bubble: Stop under the circle while the belt runs (core: with a 1 s hysteresis)
    const stop = !bubble.training && live && speed > 0.05 && caps.control;
    if (stop !== bubble.stop) {
      bubble.stop = stop;
      send('bubble');
    }
  }, 100);

  // ---------------- notifications over the game (popup window) ----------------
  // Queue as in the core (contract 7.2): at most 3 visible, newest last, each for 6000 ms,
  // then leaving: true for 220 ms and it drops out; the rest wait. Preview: /popup.html?demo=1 - three
  // notifications at once, then the next sample every 2.5 s (&scenario=long - the longest names).
  type PopupContent = Omit<K.PopupItem, 'id' | 'leaving'>;
  const RARITY_COLOR: Record<K.Rarity, string> = {
    pospolite: '#9aa5b1', rzadkie: '#4aa3ff', epickie: '#b26bff', heroiczne: '#ff5470', legendarne: '#ffa133',
  };
  const levelRarity = (n: number): K.Rarity => (n < 10 ? 'pospolite' : n < 25 ? 'rzadkie' : n < 50 ? 'epickie' : n < 80 ? 'heroiczne' : 'legendarne');
  const popups: K.PopupItem[] = [];
  const waiting: PopupContent[] = [];
  let popupNumber = 0;
  const sendPopups = () => emit('wl:popups', { items: popups } satisfies K.PopupsView);
  function pumpPopups() {
    while (waiting.length && popups.length < 3) {
      const it: K.PopupItem = { ...waiting.shift()!, id: ++popupNumber, leaving: false };
      popups.push(it);
      later(6000, () => {
        it.leaving = true;
        sendPopups();
        later(220, () => {
          popups.splice(popups.indexOf(it), 1);
          pumpPopups();
          sendPopups();
        });
      });
    }
    sendPopups();
  }
  function samplePopups(): PopupContent[] {
    const longest = (list: K.Achievement[]) => list.reduce((a, b) => (b.name.length + b.condition.length > a.name.length + a.condition.length ? b : a));
    const ofRarity = (r: K.Rarity) => {
      const list = defs.achievements.filter((a) => a.rarity === r);
      return long ? longest(list) : list[0];
    };
    const achievementPopup = (a: K.Achievement): PopupContent => ({
      kicker: t('notification.achievement.kicker', { rarity: rarityName(a.rarity) }),
      title: a.name, line: t('notification.achievement.line', { xp: defs.rarityXp[a.rarity], condition: a.condition }),
      color: RARITY_COLOR[a.rarity], rarity: a.rarity, mark: a.mark, badgeText: null, progress: null,
    });
    const level = long ? 87 : (levels?.level ?? 11) + 1;
    const rank = [...defs.ranks].reverse().find((x) => x.level <= level) ?? defs.ranks[0];
    const rarityOfLevel = levelRarity(level);
    return [
      achievementPopup(long ? longest(defs.achievements) : ofRarity('epickie')),
      {
        kicker: t('notification.level-up.kicker', { level }),
        title: long ? rank.name : t('notification.level-up.title', { level }),
        line: t(long ? 'notification.level-up.rank-line' : 'notification.level-up.line', { km: num(long ? 1234.5 : 3.2, 1) }),
        color: RARITY_COLOR[rarityOfLevel], rarity: rarityOfLevel, mark: '', badgeText: String(level), progress: 0.08,
      },
      {
        kicker: t('notification.many.kicker'), title: t('notification.many.title', { count: long ? 12 : 4 }),
        line: t('notification.many.line'), color: RARITY_COLOR.rzadkie, rarity: 'rzadkie', mark: 'korona', badgeText: null, progress: null,
      },
      achievementPopup(ofRarity('legendarne')),
      {
        kicker: t('notification.history.kicker'), title: t('notification.history.title', { level, rank: rank.name }),
        line: t('notification.history.line', { count: 7, km: num(levels?.km ?? 212, 1) }),
        color: RARITY_COLOR[rarityOfLevel], rarity: rarityOfLevel, mark: '', badgeText: String(level), progress: null,
      },
      achievementPopup(ofRarity('pospolite')),
    ];
  }
  let popupDemo = false;
  function startPopupDemo() {
    if (popupDemo || p.get('demo') !== '1') return;
    popupDemo = true;
    const samples = samplePopups();
    waiting.push(...samples.slice(0, 3));
    pumpPopups();
    let next = 3;
    setInterval(() => {
      if (waiting.length) return;
      waiting.push(samples[next++ % samples.length]);
      pumpPopups();
    }, 2500);
  }

  // ---------------- commands ----------------
  type A = Record<string, unknown>;
  const commands: Record<string, (a: A) => unknown> = {
    app_snapshot: () => ({ rev, statics: statics(), logTail: logLines, ...slices() }) satisfies K.AppSnapshot,
    ui_ready: (a) => {
      if (a.window === 'main' && sc.firstRun) later(50, () => emit('wl:navigation', { to: 'wizard', reason: 'firstRun' }));
    },
    app_quit: () => log('Quitting (mock: the window stays open)'),
    window_theme: () => {},
    window_show_main: () => undefined,
    open_folder: (a) => log(`Open folder: ${String(a.kind)} (mock)`),
    open_link: (a) => log(`Open link: ${String(a.kind)} (mock)`),
    log_tail: () => logLines,
    diagnostics_run: () => new Promise((ok) => {
      device.diagnostics = { running: true, text: t('log.report-busy') };
      send('device');
      later(1500, () => {
        device.diagnostics = { running: false, text: t('log.report-ready') };
        send('device');
        ok('logs\\diagnostyka-20261126-120000.txt');
      });
    }),

    settings_set: (a) => {
      const key = a.key as K.SettingKey;
      (settings as unknown as A)[key] = a.value;
      if (key === 'direction') {
        updateControl();
        bubble.training = settings.direction === 'training';
      }
      if (key === 'output' || key === 'keyIdle') updateControl();
      if (key === 'simulator') {
        beltState = a.value ? 'simulator' : 'streaming';
        updateDevice();
        updateControl();
        send('device');
      }
      if (key === 'theme') bubble.theme = settings.theme;
      if (key === 'floatingButton') bubble.visible = settings.floatingButton;
      send('settings', 'control', 'people', 'bubble');
    },
    thresholds_set: (a) => {
      // same clamping as App::thresholds_set (actions.rs): the changed threshold wins, the other
      // moves by the gap, and both stay within 0..maxSpeed
      const { maxSpeed: top, thresholdGap: gap } = statics();
      const v = Number(a.kmh);
      let [walk, run] = [settings.standBelow, settings.runOn];
      if (a.which === 'walk') {
        walk = v;
        if (run < walk + gap) {
          run = Math.min(top, walk + gap);
          walk = Math.min(walk, run - gap);
        }
      } else {
        run = v;
        if (run < walk + gap) {
          walk = Math.max(0, run - gap);
          run = Math.max(run, walk + gap);
        }
      }
      settings.standBelow = Math.round(walk * 10) / 10;
      settings.runOn = Math.round(run * 10) / 10;
      settings.runOff = Math.round((settings.runOn - 0.6) * 10) / 10;
      send('settings');
    },
    pad_steps_count: (a) => {
      settings.padSteps = clone(statics().padPresets[a.count as 2 | 3 | 4 | 5]);
      send('settings', 'people');
    },
    pad_step_set: (a) => {
      const i = Number(a.index);
      const step = settings.padSteps[i];
      if (!step) throw cmdError('invalid', t('common.unknown-error'));
      if (a.at !== null && a.at !== undefined) step[0] = Number(a.at);
      if (a.kmh !== null && a.kmh !== undefined) step[1] = Number(a.kmh);
      send('settings');
    },
    training_speed_set: (a) => {
      settings.trainingLevels[Number(a.index)] = Math.round(Number(a.kmh) * 10) / 10;
      send('settings', 'people');
    },
    key_capture: (a) => {
      control.keyCapturing = (a.role as K.KeyRole | null) ?? null;
      send('control');
    },
    key_set: (a) => {
      const role = a.role as K.KeyRole;
      const k = a.key as K.KeyCapture;
      control.keyCapturing = null;
      if (k.code === 'Escape') {
        send('control');
        throw cmdError('key', t('key.error.generic', { reason: t('key.reason.esc') }));
      }
      const keyName = k.code.startsWith('Key') ? k.code.slice(3) : k.code.startsWith('Digit') ? k.code.slice(5) : k.key.length === 1 ? k.key.toUpperCase() : k.code;
      const mods: KeyBindingMods = role === 'toggle' || role === 'faster' || role === 'slower' ? [...(k.ctrl ? ['ctrl' as const] : []), ...(k.alt ? ['alt' as const] : []), ...(k.shift ? ['shift' as const] : [])] : [];
      // a hotkey without modifiers or with Shift alone types a character (the core asks the Windows keyboard layouts)
      const isHotkey = role === 'toggle' || role === 'faster' || role === 'slower';
      const types = isHotkey && (mods.length === 0 || (mods.length === 1 && mods[0] === 'shift'));
      const chars = !types ? [] : k.code === 'Space' ? [' '] : k.key.length === 1 ? [k.key] : [];
      const kb = keyBinding(keyName, 0, 0, mods, typingWarningFor(chars, role !== 'toggle'));
      // as the core (klawisze.speed_problem): faster/slower differ from each other and from toggle, walk and run
      if (role === 'faster' || role === 'slower') {
        const otherPace = role === 'faster' ? settings.slowerKey : settings.fasterKey;
        const message = otherPace.name === kb.name
          ? t('key.error.pace-same')
          : [settings.toggleKey, settings.walkKey, settings.runKey].some((x) => x.name === kb.name)
            ? t('key.error.pace-collides')
            : '';
        if (message) {
          send('control');
          throw cmdError('key', message);
        }
      } else {
        const taken = [settings.fasterKey, settings.slowerKey].find((x) => x.name === kb.name);
        if (taken) {
          send('control');
          const reason = taken === settings.fasterKey
            ? t('key.reason.faster', { faster_key: taken.label })
            : t('key.reason.slower', { slower_key: taken.label });
          throw cmdError('key', t('key.error.generic', { reason }));
        }
      }
      if (role === 'walk') settings.walkKey = kb;
      else if (role === 'run') settings.runKey = kb;
      else if (role === 'faster') settings.fasterKey = kb;
      else if (role === 'slower') settings.slowerKey = kb;
      else settings.toggleKey = kb;
      Object.assign(bubble, { fasterLabel: settings.fasterKey.label, slowerLabel: settings.slowerKey.label });
      updateCollisions();
      updateControl();
      updateDevice();
      send('settings', 'control', 'device', 'bubble');
      return kb;
    },
    pad_capture_start: () => {
      control.padCapturing = true;
      send('control');
      later(1500, () => {
        if (!control.padCapturing) return;
        control.padCapturing = false;
        settings.togglePad = 'touchpad';
        control.padButtonLabel = t('pad.ps.touchpad');
        updateControl();
        send('settings', 'control');
      });
    },
    pad_capture_cancel: () => {
      control.padCapturing = false;
      send('control');
    },

    control_set: (a) => {
      control.enabled = Boolean(a.on);
      bubble.enabled = control.enabled;
      send('control', 'bubble');
    },
    control_toggle: () => commands.control_set({ on: !control.enabled }),
    training_level_set: (a) => {
      settings.trainingLevel = bubble.trainingLevel = Number(a.level) as 0 | 1 | 2 | 3;
      if (!control.enabled) commands.control_set({ on: true });
      send('settings', 'bubble');
    },
    training_level_step: (a) => {
      settings.trainingLevel = bubble.trainingLevel = Math.max(0, Math.min(3, settings.trainingLevel + Number(a.step))) as 0 | 1 | 2 | 3;
      if (!control.enabled) commands.control_set({ on: true });
      send('settings', 'bubble');
    },
    training_stop: () => commands.control_set({ on: false }),
    device_belt_stop: () => {
      movingByRemote = false;
      commands.control_set({ on: false });
    },

    device_scan: () => {
      beltState = 'scanning';
      device.devices = [];
      device.scanText = t('treadmill.list.searching');
      updateDevice();
      send('device');
      later(1500, () => {
        device.devices = [
          { address: 'C8:47:8C:12:34:56', name: settings.deviceName, rssi: -58, treadmill: true, model },
          { address: 'D1:22:33:44:55:66', name: 'URTM051', rssi: -71, treadmill: true, model: 'Urevo SpaceWalk 5L' },
          { address: 'A0:11:22:33:44:55', name: 'Mi Band 7', rssi: -80, treadmill: false, model: 'Mi Band 7' },
          { address: 'A0:11:22:33:44:56', name: '', rssi: -88, treadmill: false, model: '' },
        ];
        device.scanText = t('treadmill.list.found', { count: 2, total: 2 });
        beltState = device.remembered ? 'disconnected' : 'none';
        updateDevice();
        device.scanning = false;
        send('device');
      });
    },
    device_connect: (a) => {
      settings.deviceAddress = String(a.address);
      settings.deviceName = String(a.name);
      beltState = 'connecting';
      updateDevice();
      send('device', 'settings');
      later(1200, () => {
        beltState = 'streaming';
        updateDevice();
        updateControl();
        send('device', 'control');
      });
    },
    device_disconnect: () => {
      beltState = 'disconnected';
      updateDevice();
      updateControl();
      send('device', 'control');
    },
    device_forget: () => {
      settings.deviceAddress = '';
      settings.deviceName = '';
      beltState = 'none';
      updateDevice();
      send('device', 'settings');
    },
    device_status_action: () => {
      const action = device.status.action;
      if (action === 'scan') {
        // as the core: only the Find treadmill button opens the list, not the scan result itself
        emit('wl:navigation', { to: 'devices', reason: 'scan' });
        return commands.device_scan({});
      }
      if (action === 'disconnect' || action === 'cancel') return commands.device_disconnect({});
      if (action === 'simulatorOff') return commands.settings_set({ key: 'simulator', value: false });
      return commands.device_connect({ address: settings.deviceAddress, name: settings.deviceName });
    },
    models_refresh: () => send('models'),
    models_fetch: () => new Promise((ok) => {
      models.busy = true;
      models.status = t('models.checking');
      send('models');
      later(1000, () => {
        models.busy = false;
        models.status = t('models.up-to-date');
        send('models');
        ok(models.status);
      });
    }),
    models_add_file: () => null,
    models_remove: (a) => {
      models.items = models.items.filter((m) => m.id !== a.id || !m.removable);
      models.status = t('models.removed');
      send('models');
    },

    wizard_seed: () => ({ name: 'Szybki Wędrowiec', suggestions: ['Cicha Biegaczka', 'Dzielny Piechur', 'Wytrwała Tropicielka'], color: 'Szmaragd' }),
    name_random: () => ['Spokojny Tropiciel', 'Zwinna Kozica', 'Nocny Marek'][Math.floor(Math.random() * 3)],
    wizard_finish: (a) => {
      const w = a.result as K.WizardResult;
      const profiles = [makeProfile('Domyślny', 'Mięta', PERSON_GLYPH, w.direction)];
      if (w.game) profiles.unshift(makeProfile(w.game.name, w.game.color, GLYPHS[0].code, w.direction));
      const added = makePerson(w.name, w.color, profiles, null);
      people.people.push(added);
      people.ready = true;
      people.activePersonId = added.id;
      people.activeProfileId = added.activeProfileId;
      app.firstRun = false;
      settings.direction = w.direction;
      send('app');
      personChanged();
    },
    person_switch: (a) => {
      const o = people.people.find((x) => x.id === a.personId);
      if (!o) throw cmdError('notFound', t('common.unknown-error'));
      people.activePersonId = o.id;
      people.activeProfileId = o.activeProfileId;
      personChanged();
    },
    person_update: (a) => {
      const o = people.people.find((x) => x.id === a.personId);
      const patch = a.patch as K.PersonPatch;
      if (o && patch.name?.trim()) o.name = patch.name.trim();
      if (o && patch.color) o.color = patch.color;
      if (o?.id === people.activePersonId && patch.color) settings.personColor = patch.color;
      send('people', 'settings');
    },
    person_remove: (a) => {
      if (people.people.length < 2) throw cmdError('invalid', t('common.unknown-error'));
      people.people = people.people.filter((x) => x.id !== a.personId);
      if (people.activePersonId === a.personId) {
        people.activePersonId = people.people[0].id;
        people.activeProfileId = people.people[0].activeProfileId;
      }
      personChanged();
    },
    profile_switch: (a) => {
      const o = activePerson();
      if (!o?.profiles.some((x) => x.id === a.profileId)) throw cmdError('notFound', t('common.unknown-error'));
      people.activeProfileId = String(a.profileId);
      o.activeProfileId = people.activeProfileId;
      settings.profileColor = activeProfile()!.color;
      settings.direction = activeProfile()!.summary.direction;
      bubble.accent = settings.profileColor;
      bubble.training = settings.direction === 'training';
      updateCollisions();
      updateControl();
      send('people', 'settings', 'control', 'bubble');
    },
    game_pick: () => ({
      pickId: 'wybor-1', name: 'Baldur’s Gate 3', exe: 'C:\\Gry\\Baldurs Gate 3\\bin\\bg3.exe', exeName: 'bg3.exe',
      folderName: 'bin', icon: { color: 'Fiolet', glyph: GLYPHS[3].code, url: null }, iconColor: 'Fiolet',
    }) satisfies K.GamePick,
    game_pick_discard: () => undefined,
    profile_create: (a) => {
      const d = a.draft as K.ProfileDraft;
      const pr = makeProfile(d.name, d.color, d.glyph ?? PERSON_GLYPH, settings.direction);
      activePerson()!.profiles.push(pr);
      commands.profile_switch({ profileId: pr.id });
      return pr.id;
    },
    profile_update: (a) => {
      const pr = people.people.flatMap((o) => o.profiles).find((x) => x.id === a.profileId);
      if (!pr) throw cmdError('notFound', t('common.unknown-error'));
      const patch = a.patch as K.ProfilePatch;
      if (patch.name?.trim()) pr.name = patch.name.trim();
      if (patch.color) pr.color = pr.icon.color = patch.color;
      if (patch.glyph) pr.icon = { color: pr.color, glyph: patch.glyph, url: null };
      if (patch.online !== undefined) pr.online = patch.online;
      if (pr.id === people.activeProfileId) settings.profileColor = bubble.accent = pr.color;
      send('people', 'settings', 'bubble');
    },
    profile_duplicate: (a) => {
      const o = activePerson()!;
      const source = o.profiles.find((x) => x.id === a.profileId);
      if (!source) throw cmdError('notFound', t('common.unknown-error'));
      const copy = { ...clone(source), id: id10(r), name: t('profile.copy-name', { profile: source.name }) };
      o.profiles.push(copy);
      send('people');
      return copy.id;
    },
    profile_remove: (a) => {
      const o = activePerson()!;
      if (o.profiles.length < 2) throw cmdError('invalid', t('common.unknown-error'));
      o.profiles = o.profiles.filter((x) => x.id !== a.profileId);
      if (people.activeProfileId === a.profileId) commands.profile_switch({ profileId: o.profiles[0].id });
      send('people');
    },

    history_query: (a) => historyQuery(a.query as K.HistoryQuery),
    history_session: (a) => sessions.find((s) => s.id === a.sessionId) ?? null,
    history_session_delete: (a) => {
      const i = sessions.findIndex((s) => s.id === a.sessionId);
      if (i >= 0) sessions.splice(i, 1);
      historyVersion++;
      updateToday();
      levels = computeLevels();
      send('history', 'people', 'levels');
      toast(t('session.removed'));
    },
    history_session_hide_online: (a) => {
      const s = sessions.find((x) => x.id === a.sessionId);
      if (s?.online) s.online.hidden = Boolean(a.hidden);
      historyVersion++;
      updateToday();
      send('history');
    },

    levels_refresh: () => send('levels'),
    levels_sample_popup: () => emit('wl:popups', { items: [] }),

    account_login: (a) => new Promise((ok, reject) => {
      if (!String(a.email).includes('@')) return reject(cmdError('invalid', t('account.error.email'), { email: t('account.error.email') }));
      if (!a.password) return reject(cmdError('invalid', t('account.error.sign-in')));
      account.busy = ['login'];
      send('account');
      later(700, () => {
        const o = activePerson()!;
        o.hasAccount = true;
        o.accountName = 'Damianejro';
        Object.assign(account, { busy: [], loggedIn: true, name: 'Damianejro', email: String(a.email), userId: 'u-damianejro' });
        send('account', 'people');
        toast(t('account.signed-in', { nickname: account.name }));
        emit('wl:navigation', { to: 'online', reason: 'signedIn' });
        ok(account);
      });
    }),
    account_register: (a) => {
      const fields: Record<string, string> = {};
      if (String(a.code).length < 4) fields.code = t('account.error.code');
      if (!String(a.email).includes('@')) fields.email = t('account.error.email');
      if (String(a.password).length < 10) fields.password = t('account.error.password-short', { count: 10 });
      if (String(a.name).length < 3) fields.name = t('account.error.nickname-length', { min: 3, max: 24 });
      if (Object.keys(fields).length) throw cmdError('invalid', Object.values(fields)[0], fields);
      Object.assign(account, { loggedIn: true, verified: false, name: String(a.name), email: String(a.email), message: t('account.sign-up.done') });
      send('account');
      return account;
    },
    account_remind_password: () => {
      account.message = t('account.reset.sent');
      send('account');
    },
    account_logout: () => {
      const o = activePerson();
      if (o) Object.assign(o, { hasAccount: false, accountName: null });
      Object.assign(account, { loggedIn: false, name: '', email: '', userId: '' });
      Object.assign(online, emptyOnline());
      send('account', 'online', 'people');
      toast(t('account.signed-out'));
      emit('wl:navigation', { to: 'settings', reason: 'settings' });
    },
    account_delete: (a) => {
      if (!a.password) throw cmdError('invalid', t('account.error.sign-in'));
      commands.account_logout({});
    },
    account_change_password: (a) => {
      if (String(a.newPassword).length < 10) throw cmdError('invalid', t('account.error.password-short', { count: 10 }), { newPassword: t('account.error.password-short', { count: 10 }) });
    },
    account_send_verification: () => {
      account.verifyPolling = true;
      send('account');
      toast(t('account.email.sent-toast', { email: account.email }));
      return 'wyslano';
    },
    account_check_verified: () => account.verified,
    account_set_remember: (a) => { account.remember = Boolean(a.on); send('account'); },
    account_set_upload: (a) => { account.upload = Boolean(a.on); send('account'); },
    account_set_visibility: (a) => { account.visibility = a.value as K.SessionVisibility; send('account'); },
    account_set_live_status: (a) => {
      account.liveStatus = a.value as K.LiveStatus;
      account.live = account.liveStatus !== 'niewidoczny';
      send('account');
    },
    account_set_description: (a) => {
      const text = String(a.text ?? '').trim().replace(/\s+/g, ' ');
      if ([...text].length > 40) throw cmdError('invalid', t('account.error.about-length', { count: 40 }));
      account.description = text;
      send('account');
    },
    account_set_profile_visibility: (a) => { account.profileVisibility = a.value as K.ProfileVisibility; send('account'); },
    account_set_games_visibility: (a) => { account.gamesVisibility = a.value as K.GamesVisibility; send('account'); },
    account_rename: (a) => {
      const n = String(a.name);
      if (n.length < 3 || n.length > 24) throw cmdError('invalid', t('account.error.nickname-length', { min: 3, max: 24 }));
      account.name = n;
      send('account');
    },
    account_accept_terms: () => {
      account.terms = account.termsCurrent;
      account.termsOutdated = false;
      send('account');
      toast(t('account.terms.thanks'));
    },
    account_upload_now: () => {
      const n = account.pendingUploads;
      account.pendingUploads = 0;
      send('account');
      return n;
    },
    account_export_my_data: () => 'dane\\moje-dane-konto-20261126-120000.json',

    online_load: (a) => {
      if (!account.loggedIn) throw cmdError('loggedOut', t('account.error.signed-out'));
      const tab = a.tab as K.OnlineTab;
      // ?scenario=online-error: the accounts server does not answer (error card with retry)
      if (sc.onlineError && tab !== 'achievements') {
        online.friends = null;
        online.stats = null;
        online.invitations = null;
        send('online');
        throw cmdError('offline', t('account.error.internet'));
      }
      if (tab === 'achievements') {
        // share of players for every third achievement (the real server: from 25 accounts)
        if (!online.achievementStats) {
          const percent: Record<string, number> = {};
          defs.achievements.forEach((x, i) => {
            if (i % 3 === 0) percent[x.id] = Math.round(((i * 37) % 97) * 10 + 5) / 10;
          });
          online.achievementStats = { accounts: 214, percent };
          send('online');
        }
        return;
      }
      const firstLoad = tab === 'friends' ? online.friends === null : tab === 'ranking' ? online.ranking === null : online.people === null;
      if (firstLoad || a.force) {
        online.loading = tab === 'friends' ? ['stats', 'friends', 'invitations'] : tab === 'ranking' ? ['ranking'] : ['people'];
        send('online');
      }
      later(400, () => {
        // friends refresh every 10 s: "walking now" grows, the list is replaced in place
        if (tab === 'friends') {
          for (const f of friends) {
            if (!f.live) continue;
            const dt = now() - (f.live.since ?? now()) - f.live.activeS;
            f.live = {
              ...f.live,
              steps: f.live.steps + Math.round(dt * 1.6),
              activeS: f.live.activeS + dt,
              distanceKm: f.live.distanceKm === null ? null : f.live.distanceKm + (f.live.kmh * dt) / 3600,
            };
          }
          online.friends = friends.map((f) => ({ ...f }));
        }
        if (tab === 'ranking') online.ranking = ranking(online.ranking?.scope ?? 'tydzien');
        if (tab === 'people') commands.online_people_search(online.peopleQuery);
        online.loading = [];
        send('online');
      });
    },
    online_ranking_scope: (a) => {
      online.ranking = ranking(a.scope as K.RankingScope);
      send('online');
    },
    online_people_search: (a) => {
      const search = String(a.search ?? '').toLowerCase();
      const all = [...friends.map((f) => ({ id: f.id, name: f.name, level: f.level, weekSteps: f.week.steps, place: null, friend: true })),
        { id: 'u-ania', name: 'AniaNaBieżni', level: 31, weekSteps: 68400, place: 2, friend: false },
        { id: 'u-rekord', name: 'Rekordzista', level: 41, weekSteps: 90210, place: 1, friend: false }];
      online.peopleQuery = { search: String(a.search ?? ''), page: Number(a.page ?? 1) };
      online.people = { page: online.peopleQuery.page, hasNext: false, people: all.filter((x) => x.name.toLowerCase().includes(search)) };
      send('online');
    },
    online_person_open: (a) => {
      const f = friends.find((x) => x.id === a.userId);
      const me = a.userId === account.userId;
      const earnedList = (levels?.progress ?? []).filter((x) => x.earnedAt !== null).slice(0, 17);
      const htmlGames = sc.htmlText && f?.id === 'u-html' ? [{ game: HTML_TEXT, gameId: 'g-html', steps: 9100, distanceKm: 6.7, activeS: 4300 }] : null;
      const person: K.OnlinePerson = {
        id: String(a.userId), name: me ? account.name : f?.name ?? 'AniaNaBieżni', me,
        level: me ? levels?.level ?? 1 : f ? f.level : 31, xp: f && f.level === null ? null : 25300, achievementsCount: 17,
        // someone else's profile: the server does not send when it was earned (privacy), order from the list
        achievements: earnedList.map((x) => ({ id: x.id, earnedAt: me ? x.earnedAt : null })),
        since: now() - 200 * 86400, treadmillModel: model, friend: !!f,
        week: f?.week ?? periodTotals(41230), total: { steps: 812400, distanceKm: 601.8, activeS: 1_300_000, sessions: 214 },
        games: htmlGames ?? (f ? null : online.stats?.games ?? null), gamesHidden: !!f && !htmlGames,
        otherGames: f ? null : { steps: 5230, distanceKm: 3.9, activeS: 2810, sessions: 3, games: 2 },
        description: me ? account.description || null : (f?.description ?? null),
        today: me ? periodTotals(5120) : f ? f.today : null,
      };
      online.person = person;
      send('online');
      emit('wl:navigation', { to: 'onlinePerson', reason: 'personOpened' });
      return person;
    },
    online_invite_name: (a) => {
      toast(t('friends.invited', { nickname: String(a.name) }));
      return 'oczekuje';
    },
    online_invite_user: () => 'oczekuje',
    online_invitation_answer: (a) => {
      if (online.invitations) online.invitations.incoming = online.invitations.incoming.filter((x) => x.id !== a.invitationId);
      send('online');
      toast(t('friends.answered'));
    },
    online_invitation_withdraw: (a) => {
      if (online.invitations) online.invitations.sent = online.invitations.sent.filter((x) => x.id !== a.invitationId);
      send('online');
    },
    online_friend_remove: (a) => {
      online.friends = (online.friends ?? []).filter((x) => x.id !== a.friendId);
      send('online');
      toast(t('friends.removed'));
    },
    online_registration_code: () => {
      online.regCode = { code: 'WL-7K3M-Q9', validUntil: now() + 14 * 86400 };
      send('online');
      return online.regCode;
    },

    backup_export_summary: (a) => {
      const c = a.choice as K.ExportChoice;
      const chosen = Object.values(c.people).filter((l) => l.length > 0);
      return { people: chosen.length, profiles: chosen.flat().length, sessions: c.results ? sessions.length : 0, bytes: 48_000 + sessions.length * 900 };
    },
    backup_export: (a) => {
      const s = commands.backup_export_summary(a) as K.ExportSummary;
      toast(t('backup.export.done', { count: s.people, profiles: s.profiles, sessions: s.sessions }));
      return s;
    },
    backup_import_open: () => backupPick ? null : ({
      file: 'kopia-walklevel-2026-11-20.bieznia', appVersion: '0.5.2', hasSettings: true, hasResults: true,
      description: 'WalkLevel 0.5.2 · 2 osoby · 4 profile gier · 61 sesji',
      people: [
        { id: persons[0].id, name: persons[0].name, color: persons[0].color, profiles: 3, sessions: 48, exists: true },
        { id: 'nowa', name: 'Kuba', color: 'Limonka', profiles: 1, sessions: 13, exists: false },
      ],
    }) satisfies K.ImportPreview,
    backup_import_apply: () => {
      app.latestBackup = 'przed-importem-20261126-120000';
      send('app');
      return { peopleAdded: 1, peopleMerged: 1, profilesAdded: 1, profilesUpdated: 2, sessionsAdded: 13, backup: app.latestBackup } satisfies K.ImportReport;
    },
    backup_restore_latest: () => {
      app.latestBackup = null;
      send('app');
      toast(t('backup.import.restored'));
    },

    report_send: (a) => new Promise((ok, reject) => {
      // characters as the core counts them (code points)
      const length = [...String(a.description).trim()].length;
      if (length === 0) return reject(cmdError('invalid', t('report.error.empty')));
      if (length < 5) return reject(cmdError('invalid', t('report.error.too-short', { count: 5 - length })));
      report.busy = true;
      report.status = t('report.preparing');
      send('report');
      later(1000, () => {
        Object.assign(report, { busy: false, sentNumber: 'WL-1042', status: t('report.sent', { number: 'WL-1042' }) });
        send('report');
        ok(undefined);
      });
    }),
    report_save: () => {
      report.lastFile = 'zgloszenie-20261126-120000.zip';
      report.status = t('report.saved', { file: report.lastFile, author_email: 'kontakt@damnit.com.pl' });
      send('report');
      return report.lastFile;
    },
    update_check: (a) => {
      if (a.install) throw cmdError('unavailable', t('main.bar.update-unavailable'));
      update.busy = true;
      update.status = t('update.checking');
      send('update');
      later(900, () => {
        update.busy = false;
        update.status = update.available ? t('update.available', { new_version: update.available }) : t('update.latest', { version: app.version });
        send('update');
      });
    },

    bubble_click: () => commands.control_toggle({}),
    bubble_open: () => undefined,
    bubble_drag_start: () => undefined,
    bubble_drag_end: () => undefined,
    language_pack: () => language.pack(),
    languages_refresh: () => undefined,
    language_set: ({ code }) =>
      language.set(
        String(code),
        () => send('language'),
        () => {
          language.view.error = t('language.error.offline');
          send('language');
        },
      ),
    popup_ready: () => {
      startPopupDemo();
      return { items: popups } satisfies K.PopupsView;
    },
  };

  // Report a problem: preview states (?scenario=report-sent | report-sending |
  // report-email | report-error - sending fails with no internet)
  const reportState = p.get('scenario');
  if (reportState === 'report-sent') Object.assign(report, { sentNumber: 'WL-1042', status: t('report.sent', { number: 'WL-1042' }) });
  if (reportState === 'report-sending') Object.assign(report, { busy: true, status: t('report.preparing') });
  if (reportState === 'report-email') app.reportEndpoint = false;
  if (reportState === 'report-error') {
    commands.report_send = () => new Promise((_ok, reject) => later(600, () => reject(cmdError('offline', t('report.error.internet')))));
  }
  // ?fail=account_set_upload,thresholds_set - these commands fail as without a network and the
  // state does not change (switches must go back, tests-ui/interactions.ts)
  for (const command of (p.get('fail') ?? '').split(',').filter((n) => n in commands)) {
    commands[command] = () => new Promise((_ok, reject) => later(100, () => reject(cmdError('offline', t('account.error.internet')))));
  }

  function statics(): K.StaticData {
    return {
      appName: 'WalkLevel', author: 'damnit.com.pl Damian Skrzypiec', homepage: 'https://damnit.com.pl',
      contact: 'kontakt@damnit.com.pl', palette: PALETTE, defaultColor: 'Mięta', runAltColor: 'Malina',
      glyphs: GLYPHS, defaultGlyph: PERSON_GLYPH,
      modeNames: { keyboard: t('mode.keys.name'), gamepad: t('mode.pad.name'), treadmill: t('mode.walking.name'), training: t('mode.training.name') },
      maxSpeed: 12, hysteresis: 0.6, thresholdGap: 0.8,
      padPresets: {
        2: [[0, 1], [100, 2.5]], 3: [[0, 1], [50, 2], [100, 3]],
        4: [[0, 1], [25, 1.5], [50, 2.5], [100, 4]], 5: [[0, 1], [25, 1.5], [50, 2.5], [75, 3.5], [100, 4.5]],
      },
      padMinGap: 5, trainingRange: [0.5, 20], padSpeedRange: [0.5, 12],
      reportPeriods: [
        { seconds: 3600, label: t('report.period.1h') }, { seconds: 21600, label: t('report.period.6h') },
        { seconds: 86400, label: t('report.period.24h') }, { seconds: 604800, label: t('report.period.7d') },
      ],
      reportDefaultS: 21600, reportMinChars: 5,
      account: {
        nameMin: 3, nameMax: 24, nameRe: '^[A-Za-z0-9 _.\\-ĄĆĘŁŃÓŚŹŻąćęłńóśźż]+$',
        reservedNames: ['admin', 'administrator', 'moderator', 'damnit', 'bieznia', 'bieżnia'],
        emailRe: '^[^@\\s]{1,64}@[^@\\s]{1,190}\\.[^@\\s]{2,24}$', passwordMin: 10, codeMin: 4, gameNameMax: 40,
      },
      definitions: defs,
      driverNames: { kingsmith: t('models.kind.kingsmith'), ftms: t('models.kind.ftms') },
    };
  }

  // Person profile preview without clicking (?screen=onlinePerson): a friend's profile; &person=me - your own,
  // &person=stranger - someone outside your friends (with the games breakdown)
  if (account.loggedIn && p.get('screen') === 'onlinePerson') {
    // scenario "stranger" (test:ui): a profile outside your friends with the games breakdown and "Other games"
    const who = p.get('person') ?? (p.get('scenario') === 'stranger' ? 'stranger' : null);
    void commands.online_person_open({ userId: who === 'me' ? account.userId : who === 'stranger' ? 'u-ania' : sc.htmlText ? 'u-html' : 'u-ola' });
  }

  // Tool from design.md 11.2 available in the browser console and for the test: window.overflowing()
  void import('./overflow-check').then((m) => Object.assign(window, { overflowing: m.overflowing }));

  return {
    async invoke(command, args = {}) {
      const f = commands[command];
      if (!f) throw cmdError('unavailable', `Mock core does not know command ${command}`);
      return clone(await f(args));
    },
    async listen(event, handler) {
      const handlers = listeners.get(event) ?? new Set();
      listeners.set(event, handlers);
      handlers.add(handler);
      return () => handlers.delete(handler);
    },
  };
}
