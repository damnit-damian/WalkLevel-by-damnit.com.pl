// Contract types between the core (Rust) and the interface, 1:1 with docs/contract.md, chapter 4.
// A contract change goes into docs/contract.md first, then here (and into crates/core/src/contract.rs).

// ============================================================================
// Basic enums (values as in 0.5 and in the files)
// ============================================================================

export type Direction = 'keyboard' | 'gamepad' | 'treadmill' | 'training'; // Keys, Pad, Walking, Training
export type OutputKind = 'dry' | 'keys';           // preview / presses keys in the game
export type ThemeChoice = 'system' | 'light' | 'dark';
export type PadIdle = 'stop' | 'slow' | 'zero';    // stick released: stop / step 1 speed / 0 km/h (test)
export type KeyIdle = 'slow' | 'stop';             // Keys, no key held: the "no key" pace / the belt stops
export type KeyRole = 'walk' | 'run' | 'toggle' | 'faster' | 'slower'; // faster/slower: simulator and Training level
export type ColorName =                            // names from bieznia/paleta.py (stored in files)
  | 'Czerwień' | 'Koral' | 'Pomarańcz' | 'Morela' | 'Banan' | 'Limonka' | 'Zieleń' | 'Szmaragd'
  | 'Mięta' | 'Morski' | 'Niebo' | 'Błękit' | 'Chaber' | 'Indygo' | 'Fiolet' | 'Lawenda'
  | 'Orchidea' | 'Fuksja' | 'Róż' | 'Malina';
export type PadButton =                            // names shared by DualSense/DualShock/Xbox (pad.py)
  | 'south' | 'east' | 'west' | 'north' | 'l1' | 'r1' | 'l2' | 'r2' | 'select' | 'start'
  | 'l3' | 'r3' | 'home' | 'touchpad' | 'up' | 'down' | 'left' | 'right' | `b${number}`;
export type Link =                                 // bieznia/ble/worker.py Link
  | 'idle' | 'searching' | 'connecting' | 'connected' | 'streaming' | 'retrying'
  | 'bluetoothOff' | 'unsupported';
export type DriverId = 'kingsmith' | 'ftms' | 'symulator' | '';
export type SessionSourceKind = 'bieznia' | 'symulator';
export type SessionMode = 'gra' | 'trening';
export type SessionVisibility = 'prywatna' | 'znajomi' | 'publiczna';
export type ProfileVisibility = 'ukryty' | 'znajomi' | 'publiczny';
export type GamesVisibility = 'ja' | 'znajomi' | 'wszyscy';
export type LiveStatus = 'wszystko' | 'chodze' | 'niewidoczny'; // status shown to friends (0.6.2)
export type PanelSide = 'left' | 'right';            // friends panel side
export type RankingScope = 'tydzien' | 'miesiac' | 'razem' | 'poziom';
export type StatsScope = 'tydzien' | 'miesiac' | 'razem';
export type Rarity = 'pospolite' | 'rzadkie' | 'epickie' | 'heroiczne' | 'legendarne';
export type AchievementKind =
  | 'dystans' | 'sesja_km' | 'dzien_kroki' | 'seria' | 'gra_pierwsza' | 'trening'
  | 'gry_km' | 'gra_km' | 'start_miedzy' | 'znajomi' | 'polecenia';
export type GaugeMode = 'idle' | 'walk' | 'run' | 'offline';
export type Tone = 'accent' | 'run' | 'danger' | 'muted'; // status dot color (t.accent / t.run / t.danger / t.text_2)
export type FolderKind = 'data' | 'logs' | 'reports' | 'recordings';
export type LinkKind = 'website' | 'privacy' | 'source' | 'terms';
export type HistoryScope = 'me' | 'all';
export type HistoryRange = 'day' | 'week' | 'month' | 'all';
export type ExportRange = 'all' | 'year' | 'month';

// ============================================================================
// Shared pieces
// ============================================================================

/** A key as in osoby.json (klawisze.py Key). `label` with modifiers: "Ctrl+Shift+F8". */
export interface KeyBinding {
  scan: number;        // scan code (1..255)
  extended: boolean;
  name: string;        // "W", "Shift", "F8"
  vk: number;          // virtual key code (for the global shortcut)
  mods: Array<'ctrl' | 'alt' | 'shift' | 'win'>;
  label: string;       // read-only (computed by the core), not stored; shortcuts in the current keyboard layout
  typingWarning: string; // a shortcut that types a character (toggle, faster, slower): the warning, otherwise ''
  collisionWarning: string; // a shortcut on the key of another shortcut or of walk/run in some game profile: the warning, otherwise ''
}

/** What the UI passes on a key press while assigning a key (KeyboardEvent). */
export interface KeyCapture {
  code: string;        // KeyboardEvent.code, e.g. 'KeyW', 'ShiftLeft', 'F8', 'Numpad1'
  key: string;         // KeyboardEvent.key, a fallback name
  ctrl: boolean; alt: boolean; shift: boolean; meta: boolean;
  location: number;    // KeyboardEvent.location (tells left/right Shift and the numpad apart)
}

/** Pad step: [deflection in %, speed in km/h]. The first always starts at 0 (stick released). */
export type PadStep = [at: number, kmh: number];

/** Profile icon to draw (profile_pixmap): an image from the game or a Segoe Fluent glyph on a color. */
export interface IconRef {
  color: ColorName;
  glyph: string | null;   // a single character, e.g. ''; draw it with 'Segoe Fluent Icons', 'Segoe MDL2 Assets'
  url: string | null;     // http://icon.localhost/<file>?v=<mtime> (core protocol, chapter 7.4)
}

export interface Totals {
  steps: number;
  distanceKm: number;
  activeS: number;
  avgKmh: number;         // computed by the core (0 when activeS == 0)
}

/** Command error (a rejected invoke promise). */
export interface CmdError {
  code: ErrorCode;
  message: string;                    // in Polish, ready to show
  fields?: Record<string, string>;    // field errors from the server (e.g. {email: '…'}), shown next to the field
}
export type ErrorCode =
  | 'invalid'        // bad data (validation), message next to the field
  | 'notFound'
  | 'busy'           // the same job is already running (account_job, update, report)
  | 'offline'        // no connection
  | 'loggedOut'      // 401: the core has already signed the person out and sent a toast
  | 'updateRequired' // 426: the server requires a newer app
  | 'server'         // another server error (message from the server)
  | 'io'             // disk
  | 'device'         // treadmill / Bluetooth
  | 'key'            // unusable key (klawisze.problem)
  | 'cancelled'      // the user closed the file picker
  | 'unavailable';   // feature unavailable (e.g. updates in a build from source)

// ============================================================================
// CoreEvents
// ============================================================================

export interface SliceMap {
  app: AppInfo;
  settings: Settings;
  people: PeopleView;
  device: DeviceView;
  control: ControlView;
  levels: LevelsView | null;   // null: no person or no history
  history: HistoryStamp;
  account: AccountView;        // account of the SELECTED person
  online: OnlineView;          // server data for the selected person (cache)
  update: UpdateView;
  report: ReportView;
  models: ModelsView;
  bubble: BubbleView;          // for the "bubble" window
  language: LanguageView;      // 0.6.4: language (docs/i18n.md)
}
export type SliceName = keyof SliceMap;

// ============================================================================
// Language (0.6.4, docs/i18n.md)
// ============================================================================

/** Where a language comes from: built into the program, from the installer, downloaded, or downloadable from the repository. */
export type LanguageAvailability = 'built-in' | 'installed' | 'downloaded' | 'download';

export interface LanguageEntry {
  code: string;                // BCP 47: "en", "pl", "pt-BR"
  name: string;                // name in that language ("Polski")
  englishName: string;
  status: 'complete' | 'in-progress';
  direction: 'ltr' | 'rtl';
  availability: LanguageAvailability;
}

export interface LanguageView {
  chosen: string;              // the choice (stored in the shared settings)
  shown: string;               // language on screen (differs until the chosen one is downloaded)
  direction: 'ltr' | 'rtl';
  languages: LanguageEntry[];
  download: { code: string; done: number; total: number } | null;
  error: string | null;        // last download error (message in the current language)
}

/** Packs of the on-screen language for a window (`language_pack`); the window has the built-in pack itself. */
export interface LanguagePack {
  code: string;
  direction: string;
  overlays: { code: string; texts: Record<string, string> }[];
}
export interface SliceEvent<K extends SliceName = SliceName> {
  rev: number;
  slice: K;
  value: SliceMap[K];
}

export interface AppSnapshot extends SliceMap {
  rev: number;
  statics: StaticData;         // only in the snapshot, does not change while running
  logTail: string[];           // last 500 lines of the Log
}

export interface Toast { text: string; kind: 'info' | 'error' }

export type Route =
  | 'main' | 'devices' | 'settings' | 'log' | 'report' | 'profile' | 'profileNew' | 'person'
  | 'wizard' | 'history' | 'session' | 'export' | 'import' | 'models' | 'account' | 'online'
  | 'onlinePerson' | 'achievements' | 'trail';
export interface NavRequest {
  to: Route;
  /** 'scan' - scan results; 'firstRun' - no person; 'signedIn' - after signing in;
   *  'personOpened' - an online profile was opened; 'settings' - after deleting or signing out of the account */
  reason: 'scan' | 'firstRun' | 'signedIn' | 'personOpened' | 'settings';
  /** for 'account': the form mode */
  accountMode?: AccountFormMode;
}

/** Telemetry (wl:telemetry): everything that changes every frame. */
export interface Telemetry {
  tMs: number;                 // monotonic core time in ms
  speedKmh: number;            // smoothed belt speed (Control.speed)
  live: boolean;               // fresh data from the treadmill
  enabled: boolean;            // control is on
  mode: GaugeMode;             // gauge / button color
  active: number;              // highlighted chip: zone (0-2), pad step, training level; -1 none
  caption: string;             // caption under the gauge (chapter 9.2)
  steps: number | null;        // treadmill step counter
  cadence: number | null;      // steps/min
  distanceKm: number;          // cumulative since the app started
  activeS: number;             // cumulative moving time
  beltTargetKmh: number | null;// last speed sent to the belt (null: not controlling it)
  pad: PadTelemetry | null;    // null when the pad is not being read
}
export interface PadTelemetry {
  name: string | null;         // null: no pad visible
  deflection: number;          // 0..1
  step: number;                // step index (0 = released)
  statusText: string;          // pad_status_text() (chapter 9.2)
}

// ============================================================================
// Static data (only in the snapshot)
// ============================================================================

export interface StaticData {
  appName: 'WalkLevel';
  author: string;              // 'damnit.com.pl Damian Skrzypiec'
  homepage: string;            // 'https://damnit.com.pl'
  contact: string;             // 'kontakt@damnit.com.pl'
  palette: PaletteColor[];     // 20 colors in the order from paleta.py
  defaultColor: ColorName;     // 'Mięta'
  runAltColor: ColorName;      // 'Malina' (run color when the profile color is close to the run color)
  glyphs: Array<{ name: string; code: string }>; // ICON_GLYPHS (komponenty.py), 12 entries; name: key profile.icon.<name>
  defaultGlyph: string;        // '' (walking figure, Default profile)
  modeNames: Record<Direction, string>; // Keys, Pad, Walking, Training
  maxSpeed: number;            // mapping.max_speed from config.toml (12.0), the top of the gauge in Walking mode
  hysteresis: number;          // 0.6 - run_off = run_on - 0.6
  thresholdGap: number;        // 0.8 - smallest gap between the walk and run thresholds (HYSTERESIS + 0.2)
  padPresets: Record<2 | 3 | 4 | 5, PadStep[]>;
  padMinGap: number;           // 5 (percentage points between steps)
  trainingRange: [number, number];   // [0.5, 20]
  padSpeedRange: [number, number];   // [0.5, 12]
  reportPeriods: Array<{ seconds: number; label: string }>; // 1 h, 6 h (default), 24 h, 7 days
  reportDefaultS: number;      // 21600
  reportMinChars: number;      // 5
  account: AccountRules;
  definitions: LevelDefinitions;
  driverNames: Record<string, string>;  // {kingsmith: 'KingSmith', ftms: 'Bluetooth FTMS'}
}
export interface PaletteColor {
  name: ColorName;
  hue: number;
  dark: string;     // text/accent shade in the dark theme (and the "swatch": dots, avatars, charts)
  light: string;    // text/accent shade in the light theme
}
export interface AccountRules {
  nameMin: 3; nameMax: 24;
  nameRe: string;              // '^[A-Za-z0-9 _.\\-ĄĆĘŁŃÓŚŹŻąćęłńóśźż]+$'
  reservedNames: string[];     // admin, administrator, moderator, damnit, bieznia, bieżnia
  emailRe: string;             // '^[^@\\s]{1,64}@[^@\\s]{1,190}\\.[^@\\s]{2,24}$'
  passwordMin: 10;
  codeMin: 4;                  // invitation code
  gameNameMax: 40;
}

// --- levels (bieznia/poziomy/definicje.json, version 1) ---
export interface LevelDefinitions {
  version: number;
  xpPerKm: number;                         // 100
  rarityXp: Record<Rarity, number>;        // 20 / 100 / 500 / 1200 / 2500
  rarities: Rarity[];                      // most common first
  levelsXp: number[];                      // 100 entries: XP needed for level n (index n-1)
  ranks: Rank[];                           // 39 ranks
  achievements: Achievement[];             // 61 achievements, in file order
  rules: { restDaysPer7: number; minKmPerStreakDay: number };
}
export interface Rank { level: number; name: string; about: string }
export interface Achievement {
  id: string;
  kind: AchievementKind;
  rarity: Rarity;
  mark: string;          // glyph on the badge (drawn by the UI, odznaki.py)
  name: string;
  flavor: string;        // "klimat" (flavor text)
  condition: string;     // "warunek" (condition)
  km: number | null;     // trail milestone (only kind === 'dystans')
  params: Record<string, number | string>; // remaining fields from the file (km, dni, kroki, gier, od, do, ile, km_dziennie)
}

// ============================================================================
// Slice: app
// ============================================================================

export interface AppInfo {
  version: string;             // '0.6.0' (or 'dev' when built from source)
  title: string;               // 'WalkLevel 0.6.0 by damnit.com.pl'
  installed: boolean;          // installed build (FROZEN), updates work
  dataDir: string;             // %LOCALAPPDATA%\Bieznia
  firstRun: boolean;           // no dane/osoby.json -> wizard 'first'
  legacy02: boolean;           // found dane/ustawienia.json from 0.2 (the wizard moves it over)
  updatedFrom: string | null;  // previous version on the first start after an update
  latestBackup: string | null; // folder name dane/kopie/przed-importem-* (the "Restore…" button)
  accountsEnabled: boolean;    // config [konto] address is set and valid
  reportEndpoint: boolean;     // config [zgloszenia] address is set -> "Send report", otherwise "Prepare an e-mail with logs"
  windowFocused: boolean;      // the main window has focus (to check the e-mail again; informational)
}

// ============================================================================
// Slice: settings - flat settings of the ACTIVE person and their ACTIVE profile
// (dane.Store.flat: defaults < shared < person appearance < profile)
// ============================================================================

export interface Settings {
  // --- shared (osoby.json "wspolne") ---
  deviceAddress: string;
  deviceName: string;
  beltControl: boolean;        // start and stop the belt together with control
  quickStop: boolean;          // quick stop (braking = the character stops)
  toggleKey: KeyBinding;       // F8 by default
  fasterKey: KeyBinding;       // faster (simulator, Training level); if not stored, config.toml [hotkeys] sim_faster, then F7
  slowerKey: KeyBinding;       // slower; if not stored, config.toml [hotkeys] sim_slower, then F6
  togglePad: PadButton | '';   // pad button that works like F8
  simulator: boolean;
  record: boolean;             // record transitions to nagrania/
  detailedLogs: boolean;       // detailed Bluetooth logs
  // --- person appearance (osoby.json osoba.wyglad) ---
  theme: ThemeChoice;
  largeText: boolean;          // +15% on all text
  alwaysOnTop: boolean;
  floatingButton: boolean;
  showPersonSwitch: boolean;
  showProfileSwitch: boolean;
  achievementPopups: boolean;  // NEW in the stored data (0.5 kept it in memory only, chapter 10)
  achievementSound: boolean;   // NEW in the stored data
  friendsNotify: boolean;      // 0.6.2: a toast in the window when a friend starts walking (false by default)
  // --- friends panel (0.6.2, shared since there is one window) ---
  friendsPanel: boolean;       // panel at the side of the window (true by default)
  friendsPanelSide: PanelSide; // 'right' by default
  friendsPanelCollapsed: boolean; // collapsed to a 64 px strip (window 224 px narrower)
  // --- game profile (osoby.json profil.ustawienia) ---
  direction: Direction;
  output: OutputKind;
  walkKey: KeyBinding;         // W by default
  runKey: KeyBinding;          // Shift by default
  standBelow: number;          // km/h, below it you stand (Walking)
  runOn: number;               // km/h, from here on you run
  runOff: number;              // = runOn - 0.6 (read-only in the UI)
  idleSpeed: number;           // Keys: no key held
  walkSpeed: number;           // Keys: walk
  runSpeed: number;            // Keys: walk + run
  keyHoldS: number;            // Keys: seconds to hold before the belt speeds up (0, 1, 2 or 3; 0 - at once; releasing acts at once)
  keyIdle: KeyIdle;            // Keys: with no key held, a slow pace or the belt stops (slow by default)
  padSteps: PadStep[];         // 2..5 steps
  padIdle: PadIdle;
  trainingLevels: [number, number, number, number];
  trainingLevel: 0 | 1 | 2 | 3;
  // --- derived, read-only ---
  profileColor: ColorName;     // active profile color = theme accent
  personColor: ColorName;
}
/** Keys the UI can change with settings_set (the rest have their own commands). */
export type SettingKey =
  | 'beltControl' | 'quickStop' | 'togglePad' | 'simulator' | 'record' | 'detailedLogs'
  | 'theme' | 'largeText' | 'alwaysOnTop' | 'floatingButton' | 'showPersonSwitch'
  | 'showProfileSwitch' | 'achievementPopups' | 'achievementSound'
  | 'friendsPanel' | 'friendsPanelSide' | 'friendsPanelCollapsed' | 'friendsNotify'
  | 'direction' | 'output' | 'idleSpeed' | 'walkSpeed' | 'runSpeed' | 'keyHoldS' | 'keyIdle' | 'padIdle';

// ============================================================================
// Slice: people - people and game profiles
// ============================================================================

export interface PeopleView {
  ready: boolean;              // false = there is no person yet (wizard 'first')
  activePersonId: string;
  activeProfileId: string;
  askAtStart: boolean;         // osoby.json "pytaj_przy_starcie" (0.5 stores it but does not use it; carried over unchanged)
  people: Person[];
}
export interface Person {
  id: string;                  // 10 hex characters
  name: string;
  color: ColorName;
  activeProfileId: string;
  profiles: GameProfile[];
  todaySteps: number;          // "N steps today" in the people list (history_today)
  hasAccount: boolean;         // the person is signed in to an online account
  accountName: string | null;  // account nickname (Settings > Account and people)
}
export interface GameProfile {
  id: string;                  // 10 hex characters
  name: string;
  color: ColorName;
  iconColor: ColorName | null; // color picked from the game icon (suggested in the palette)
  icon: IconRef;
  exe: string | null;          // full path of the game exe (only to show the file/folder name)
  online: boolean;             // "Show this game on the online account"
  summary: ProfileSummary;     // for the profile row in Settings (profile_summary)
}
/** Data for "Keys · 1.5 / 2.5 km/h" etc.: profile settings merged with the defaults. */
export interface ProfileSummary {
  direction: Direction;
  walkSpeed: number; runSpeed: number;     // keyboard
  padStepCount: number; padMaxKmh: number; // gamepad
  trainingMin: number; trainingMax: number;// training
  standBelow: number;                      // treadmill
}

/** Game picked in the file picker (profil.py GamePick). Its icon sits temporarily in dane/ikony/nowa-*.png. */
export interface GamePick {
  pickId: string;              // pick id, passed when creating or changing a profile
  name: string;                // game name (ikony.game_name)
  exe: string;                 // full path
  exeName: string;             // 'Game.exe'
  folderName: string;          // name of the folder above the exe
  icon: IconRef;               // url of the temporary icon, or glyph null + url null
  iconColor: ColorName;        // color from the icon (or the default)
}

// ============================================================================
// Slice: device - treadmill and Bluetooth
// ============================================================================

export interface Capabilities {
  speedMin: number; speedMax: number; speedStep: number;
  startSpeed: number; startDelayS: number;
  acksCommands: boolean; pause: boolean; steps: boolean;
  incline: [number, number, number] | null;
  telemetryS: number; minCommandGapS: number;
  control: boolean;            // the app can start, stop and change the speed
}
export interface DeviceInfo {
  model: string;               // 'Urevo SpaceWalk 5L'
  driver: DriverId;
  profile: string;             // model profile id
  name: string;                // Bluetooth name
  firmware: string;
  simulated: boolean;
}
export interface FoundDevice {
  address: string;
  name: string;
  rssi: number;
  treadmill: boolean;
  model: string;               // model_name(name); when equal to name, the UI writes "Treadmill"
}
export type StatusAction = 'scan' | 'cancel' | 'disconnect' | 'retry' | 'simulatorOff';
export interface LinkStatus {    // status card on the main screen (render_link)
  tone: Tone;
  busy: boolean;               // the dot pulses
  title: string;
  sub: string;
  action: StatusAction;        // what device_status_action does
  actionLabel: string;         // 'Find treadmill' | 'Cancel' | 'Disconnect' | 'Try again' | 'Turn off the simulator'
  primary: boolean;            // highlighted button
}
export interface DeviceView {
  link: Link;
  linkText: string;
  status: LinkStatus;
  device: DeviceInfo | null;   // what the treadmill reported (or null before connecting)
  caps: Capabilities;          // known from the model profile before connecting, then from the treadmill
  remembered: boolean;         // a treadmill is remembered (the "Forget" button is enabled)
  label: string;               // render_device_label (2 lines, '\n')
  scanning: boolean;
  scanText: string;            // 'Looking for treadmills nearby (about 6 s)…' | 'Treadmills: 1. Other devices: 3.' | scan error
  devices: FoundDevice[];      // treadmills first; at most 12 others
  bluetoothOff: boolean;       // empty list: how to turn on Bluetooth instead of "I can't see a treadmill"
  diagnostics: { running: boolean; text: string }; // 'Collecting the report, this takes about 30 s…' / 'Report saved. …'
}

// ============================================================================
// Slice: control
// ============================================================================

export interface ControlView {
  enabled: boolean;
  direction: Direction;
  setsSpeed: boolean;          // keyboard/gamepad/training: the app drives the belt and presses nothing
  hint: string;                // render_output_hint (hint under the mode tiles), chapter 9.3
  subtitle: string;            // render_control_subtitle (next to the key), chapter 9.4
  toggleLabel: string;         // 'F8' / 'Ctrl+Shift+F8'
  walkName: string; runName: string;
  padButtonLabel: string;      // '' when none; "Panel dotykowy", "A"…
  padCapturing: boolean;       // waiting for a pad button (up to 10 s)
  keyCapturing: KeyRole | null;// the UI is assigning a key (global shortcut paused)
  beltCommands: boolean;       // belt_commands_possible()
}

// ============================================================================
// Slice: levels - level, rank and achievements of the active person
// ============================================================================

export interface LevelsView {
  personId: string;
  km: number;                  // total distance (trusted sessions from the treadmill)
  xp: number;
  level: number;
  maxLevel: number;            // 100
  levelFloorXp: number;
  levelCeilingXp: number;      // == floor at the top level
  levelFraction: number;       // 0..1
  kmToNextLevel: number;
  rank: Rank;
  nextRank: Rank | null;
  earnedCount: number;
  total: number;
  /** All achievements in definition order. The UI derives: earned (newest first), closest
   *  (not earned with current > 0, largest fraction, 3 of them), trail (kind 'dystans'). */
  progress: AchievementProgress[];
}
export interface AchievementProgress {
  id: string;
  earnedAt: number | null;     // end of the session that crossed the threshold (UTC s)
  current: number;
  target: number;
  fraction: number;            // 1 when earned
}

// ============================================================================
// Slice: history - only a change stamp; history data comes from history_query
// ============================================================================

export interface HistoryStamp {
  available: boolean;          // database open (false: locked or damaged, the app runs without history)
  stamp: string;               // changes when the content changes (history.version() + day + people/profiles)
}

export interface HistoryQuery { scope: HistoryScope; range: HistoryRange }
export interface HistoryView {
  query: HistoryQuery;
  stamp: string;               // the same as HistoryStamp.stamp when computed
  many: boolean;               // more than one person (show the Mine/Everyone switch)
  everyone: boolean;           // many && scope === 'all'
  totals: Totals;
  chart: HistoryChart;
  groupKey: 'profile' | 'person';
  groups: HistoryGroup[];      // most steps first
  recent: SessionRow[];        // last 8
  online: boolean;             // some person has an account (show the eye next to sessions)
}
export interface HistoryChart {
  hourly: boolean;             // range 'day': 24 hourly bars
  /** label: 'YYYY-MM-DD' (daily) or 'HH' (hourly). parts: {profile/person name: steps} */
  bars: Array<{ label: string; weekday: number | null; parts: Array<{ name: string; steps: number }> }>;
  colors: Record<string, string>; // name -> swatch color (hex)
  legend: string[];            // at most 6 names, sorted
  empty: boolean;
}
export interface HistoryGroup {
  name: string;
  totals: Totals;
  share: number;               // 0..1 share of the steps
  color: string;               // swatch hex
  icon: IconRef | null;        // profile (groupKey 'profile')
  avatarColor: ColorName | null; // person (groupKey 'person')
}
export interface SessionRow {
  id: string;
  start: number; end: number;
  personId: string; personName: string;
  profileId: string; profileName: string;
  steps: number; distanceKm: number; activeS: number; avgKmh: number;
  source: SessionSourceKind;
  mode: SessionMode;
  icon: IconRef;
  online: OnlineMark | null;   // null: a person without an account or a simulator session
}
export interface OnlineMark {
  hidden: boolean;             // hidden online (only you see it)
  sent: boolean;               // the server has the current version
  rejected: string | null;     // why the server rejected it (waiting for a retry)
}
export interface SessionDetail extends SessionRow {
  cadence: number | null;      // steps/min (when activeS >= 30)
  wholeS: number;              // end - start
  deviceModel: string;
  driver: string;
  firmware: string;
  appVersion: string;
  tzOffsetMin: number;
  linked: boolean;             // the session's person has an account (deleting also removes it from the account)
}

// ============================================================================
// Slice: account - online account of the SELECTED person
// ============================================================================

export type AccountFormMode = 'login' | 'register' | 'reset' | 'registered';
export type AccountAction =
  | 'login' | 'register' | 'reset' | 'logout' | 'delete' | 'password' | 'verify' | 'verified'
  | 'refresh' | 'upload' | 'profile' | 'terms' | 'export' | 'live' | 'invite' | 'answer'
  | 'removeFriend' | 'regCode' | 'person' | 'loadFriends' | 'loadStats' | 'loadInvitations'
  | 'loadRanking' | 'loadPeople' | 'deleteSession';
export interface AccountView {
  enabled: boolean;            // online accounts are available at all (server address)
  personId: string;
  loggedIn: boolean;
  userId: string;
  name: string;                // nickname
  email: string;
  verified: boolean;
  upload: boolean;             // "Upload my sessions"
  visibility: SessionVisibility;
  live: boolean;               // live state goes to friends (= liveStatus !== 'niewidoczny')
  liveStatus: LiveStatus;      // "Show game and pace" / "Only show that I'm walking" / "Invisible"
  description: string;         // description for friends (up to 40 characters)
  profileVisibility: ProfileVisibility;
  gamesVisibility: GamesVisibility;
  terms: string;               // accepted terms version
  termsCurrent: string;        // current one (from the server)
  termsOutdated: boolean;      // the "accept the new terms" card
  gamesAllowed: boolean;       // game names may be sent
  remember: boolean;           // "Remember sign-in"
  termsUrl: string;            // config [konto] regulamin (terms URL)
  busy: AccountAction[];       // running jobs of this person
  message: string;             // account_message: the last message of the account form or settings
  verifyPolling: boolean;      // after the link is sent the core checks by itself whether it was clicked
  pendingUploads: number;      // sessions waiting to be uploaded (informational)
}

// ============================================================================
// Slice: online - server data (a cache, cleared when the person changes)
// ============================================================================

export interface OnlineView {
  personId: string;
  loading: Array<'stats' | 'friends' | 'invitations' | 'ranking' | 'people' | 'person' | 'achievementStats'>;
  stats: OnlineStats | null;               // "My online results · this week"
  friends: Friend[] | null;
  invitations: Invitations | null;
  ranking: { scope: RankingScope; rows: RankingRow[] } | null;
  people: PeoplePage | null;
  peopleQuery: { search: string; page: number };
  person: OnlinePerson | null;             // last opened profile
  regCode: RegistrationCode | null;
  achievementStats: AchievementStats | null; // Achievements screen: online_load('achievements'), at most once a day
}
/** GET osiagniecia/statystyki: below an account threshold the server sends no percentages (accounts null, percent {}). */
export interface AchievementStats { accounts: number | null; percent: Record<string, number> }
/** Person profile: games outside the list (inne_gry), an "Other games (N)" row without names. */
export interface OtherGames { steps: number; distanceKm: number; activeS: number; sessions: number | null; games: number }
export interface PeriodTotals { steps: number; distanceKm: number; activeS: number; sessions: number | null }
export interface GameTotals { game: string; gameId: string | null; steps: number; distanceKm: number; activeS: number } // game '' = "no game"
export interface OnlineStats extends PeriodTotals { games: GameTotals[] | null }
/** A friend's live state: distanceKm/mode/game are null without that person's consent; game is null for a hidden game ("In a game"). */
export interface LiveState {
  kmh: number; steps: number; activeS: number;
  since: number | null;        // od_utc_s
  distanceKm: number | null;   // distance of the current session
  mode: SessionMode | null;
  game: string | null;
}
export interface Friend {
  id: string; name: string;
  level: number | null;        // null without that person's consent (level hidden)
  xp: number | null;
  description: string | null;  // description for friends
  live: LiveState | null;      // walking now
  week: PeriodTotals;          // this week (from Monday, Polish time)
  today: PeriodTotals | null;  // 0.6.2: today (calendar day, Polish time); null - the server did not send it
}
export interface InvitationPerson { id: string; name: string }
export interface Invitation { id: string; person: InvitationPerson; createdAt: number | null }
export interface Invitations { incoming: Invitation[]; sent: Invitation[] }
export interface RankingRow {
  place: number; id: string; name: string; me: boolean;
  level: number | null; steps: number; distanceKm: number;
}
export interface PeoplePage {
  page: number; hasNext: boolean;
  people: Array<{ id: string; name: string; level: number | null; weekSteps: number; place: number | null; friend: boolean }>;
}
export interface OnlinePerson {
  id: string; name: string; me: boolean;
  level: number | null; xp: number | null; achievementsCount: number | null;
  achievements: Array<{ id: string; earnedAt: number | null }> | null; // osiagniecia_lista; null - the server did not send it; earnedAt null - someone else's profile (no earn time)
  since: number | null;        // od_utc_s
  treadmillModel: string | null;
  friend: boolean;
  week: PeriodTotals | null;   // this week
  total: PeriodTotals | null;
  today: PeriodTotals | null;  // 0.6.2: today; null - do not show
  games: GameTotals[] | null;  // profile: gry[].nazwa, stats: gry[].gra
  otherGames: OtherGames | null; // inne_gry; null - none
  gamesHidden: boolean;        // the server sent "gry": null, the person does not show the breakdown
  description: string | null;  // description for friends (only a friend and the owner)
}
export interface RegistrationCode { code: string; validUntil: number | null }

// ============================================================================
// Slices: update, report, models, bubble
// ============================================================================

export interface UpdateView {
  available: string | null;    // a newer version (silent check at startup)
  busy: boolean;
  status: string;              // 'Checking for updates…' / 'Downloading version 0.6.1: 45%' / 'You have the latest version' / an error
  installing: boolean;         // the installer is running, the app is about to close
}
export interface ReportView {
  busy: boolean;
  status: string;              // text under the buttons (sent / saved / error)
  lastFile: string | null;     // name of the .zip package
  sentNumber: string | null;   // report number from the server
}
export interface ModelItem {
  id: string; name: string; driver: DriverId; driverName: string;
  match: string[];
  caps: Capabilities;
  generic: boolean;            // brand profile (short name prefixes)
  mine: boolean;               // matches the remembered treadmill
  source: 'builtin' | 'extra';
  removable: boolean;          // source !== 'builtin'
}
export interface ModelsView { items: ModelItem[]; busy: boolean; status: string }
export interface BubbleView {   // the "bubble" window
  visible: boolean;
  enabled: boolean;
  theme: ThemeChoice;
  accent: ColorName;            // profile color
  training: boolean;            // Training mode: +, − and Stop next to the circle (window 88 × 84 instead of 56 × 56)
  stop: boolean;                // outside Training: the belt is moving (1 s hysteresis) and the treadmill accepts stop, so Stop under the circle (window 56 × 84)
  trainingLevel: 0 | 1 | 2 | 3;
  fasterLabel: string;          // faster/slower key names for the + and − tooltips
  slowerLabel: string;
}

// ============================================================================
// Achievement popups (the "popup" window)
// ============================================================================

export interface PopupItem {
  id: number;                  // increasing number (key in {#each})
  kicker: string;              // 'ACHIEVEMENT · EPIC' / 'LEVEL UP · LEVEL 12' / 'FROM YOUR HISTORY'
  title: string;
  line: string;
  color: string;               // hex (rarity color or accent)
  rarity: Rarity;
  mark: string;                // badge glyph ('' with badgeText)
  badgeText: string | null;    // level number instead of a glyph
  progress: number | null;     // bar to the next level
  leaving: boolean;            // leaving (220 ms animation), then dropped from the list
}
export interface PopupsView {
  items: PopupItem[];          // at most 3, the newest LAST (drawn at the bottom)
}

// ============================================================================
// Arguments of compound commands
// ============================================================================

export interface WizardResult {
  mode: 'first' | 'add';
  name: string;
  color: ColorName;
  copyProfiles: boolean;       // only 'add': copy the profiles and appearance of the current person
  game: { pickId: string; name: string; color: ColorName } | null; // a profile from the game (besides Default)
  direction: Direction;        // set in the active profile of the new person
}
export interface WizardSeed {   // suggestions when the wizard starts
  name: string;                // nazwy.random_name(taken)
  suggestions: string[];       // 3 others
  color: ColorName;            // a random free color
}
export interface ProfileDraft {
  name: string;
  color: ColorName;
  iconColor: ColorName | null;
  glyph: string | null;
  pickId: string | null;       // game from game_pick (icon and exe)
  copyFromActive: boolean;     // copy of the active profile's control settings
}
export interface ProfilePatch {
  name?: string;
  color?: ColorName;
  glyph?: string;              // sets the glyph and removes the game icon
  pickId?: string;             // new game: icon, exe, iconColor
  online?: boolean;
}
export interface PersonPatch { name?: string; color?: ColorName }

export interface ExportChoice {
  people: Record<string, string[]>;    // person -> chosen profile ids (empty list = person skipped)
  settings: boolean;
  results: boolean;
  logs: boolean;
  range: ExportRange;
}
export interface ExportSummary { people: number; profiles: number; sessions: number; bytes: number }
export interface ImportPreview {
  file: string;                // file name
  appVersion: string;
  hasSettings: boolean;
  hasResults: boolean;
  description: string;         // kopia.describe()
  people: Array<{ id: string; name: string; color: ColorName; profiles: number; sessions: number; exists: boolean }>;
}
export interface ImportChoice {
  people: string[];
  settings: boolean;
  results: boolean;
  newPerson: string[];         // existing people to add as new instead of merging
  keepMySettings: boolean;
}
export interface ImportReport {
  peopleAdded: number; peopleMerged: number;
  profilesAdded: number; profilesUpdated: number;
  sessionsAdded: number;
  backup: string | null;       // folder of the backup taken before the import
}

// ============================================================================
// UI additions: named unions of command arguments and results from chapter 6
// (the contract tables describe them as String with a list of values)
// ============================================================================

export type WindowLabel = 'main' | 'popup' | 'bubble';
export type ThresholdWhich = 'walk' | 'run';
export type WizardMode = WizardResult['mode'];
export type GamePickKind = 'folder' | 'file';
export type OnlineTab = 'friends' | 'ranking' | 'people' | 'me' | 'achievements'; // achievements: achievement stats (Achievements screen)
export type InviteState = 'oczekuje' | 'przyjeta';
export type VerificationResult = 'wyslano' | 'potwierdzony';
export type NavReason = NavRequest['reason'];

/** Core events (chapter 3.1): name -> payload. */
export interface CoreEvents {
  'wl:state': SliceEvent;
  'wl:telemetry': Telemetry;
  'wl:toast': Toast;
  'wl:log': string;
  'wl:navigation': NavRequest;
  'wl:panel-window': boolean;    // 0.6.3: after the window is resized for the panel; WebView shifted left (left panel collapsed)
  'wl:popups': PopupsView;
}
