// The only place with invoke/listen in the interface (docs/architecture.md, docs/contract.md ch. 6).
// Screens call only the functions in this file. In a plain browser (without Tauri) the same
// functions are served by the mock core (src/dev/mock.ts), loaded only then (never in the
// production build).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type * as K from './contract';
import { t } from './texts';

/** The window runs in Tauri (WebView2 with the core), not in a plain browser. */
export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export interface Backend {
  invoke(command: string, args?: Record<string, unknown>): Promise<unknown>;
  listen(event: string, handler: (payload: unknown) => void): Promise<() => void>;
}

let backend: Promise<Backend> | null = null;

// The mock core stays out of the production build (`vite build`); `npm run dev` and the view
// tests (`vite build --mode mock`) include it.
const mockCore = (): Promise<Backend> =>
  import.meta.env.MODE !== 'production'
    ? import('../dev/mock').then((m) => m.createMockCore())
    : Promise.reject(new Error('WalkLevel runs only inside its Tauri window.'));

function getBackend(): Promise<Backend> {
  backend ??= inTauri
    ? Promise.resolve<Backend>({
        invoke: (command, args) => invoke(command, args),
        listen: (event, handler) => listen(event, (e) => handler(e.payload)),
      })
    : mockCore();
  return backend;
}

/** A rejected command promise always carries a CmdError (with a message ready to show). */
export function isCmdError(e: unknown): e is K.CmdError {
  return typeof e === 'object' && e !== null && 'code' in e && 'message' in e;
}

type UiErrorKind = 'error' | 'rejection' | 'command' | 'command-error';

/** Errors already in the log - their unhandled rejection is not logged again. */
const loggedErrors = new WeakSet<object>();

function describeError(e: unknown): string {
  if (e instanceof Error) {
    const frame = e.stack?.split('\n').find((line) => line.includes('@') || line.trim().startsWith('at '));
    return `${e.name}: ${e.message}${frame ? ` (${frame.trim()})` : ''}`;
  }
  if (typeof e === 'string') return e;
  try {
    return JSON.stringify(e) ?? String(e);
  } catch {
    return String(e);
  }
}

/** Error of the interface to the core log; it never reports its own failure. */
export function logUiError(kind: UiErrorKind, message: string): void {
  if (!inTauri) return;
  invoke('log_ui_error', { kind, message }).catch(() => undefined);
}

/** window.onerror and unhandled promises of this window go to the core log. */
export function logUiErrors(): void {
  if (!inTauri) return;
  addEventListener('error', (e) => {
    logUiError('error', `${e.message || describeError(e.error)} @ ${e.filename}:${e.lineno}:${e.colno}`);
  });
  addEventListener('unhandledrejection', (e) => {
    const reason: unknown = e.reason;
    if (typeof reason === 'object' && reason !== null && loggedErrors.has(reason)) return;
    if (isCmdError(reason)) logUiError('command-error', `code ${reason.code}`);
    else logUiError('rejection', describeError(reason));
  });
}

function toCmdError(command: string, e: unknown): K.CmdError {
  if (isCmdError(e)) return e;
  // Unexpected error (e.g. an unregistered command or one the window may not call): never a raw
  // message for the player.
  console.error('Command error', e);
  logUiError('command', `${command}: ${describeError(e)}`);
  const error: K.CmdError = { code: 'server', message: t('common.unknown-error') };
  loggedErrors.add(error);
  return error;
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const b = await getBackend();
  try {
    return (await b.invoke(command, args)) as T;
  } catch (e) {
    throw toCmdError(command, e);
  }
}

/** Listens to a core event; returns the function that ends listening. */
export async function subscribe<N extends keyof K.CoreEvents>(
  event: N,
  handler: (payload: K.CoreEvents[N]) => void,
): Promise<() => void> {
  const b = await getBackend();
  return b.listen(event, (payload) => handler(payload as K.CoreEvents[N]));
}

// ============================================================================
// 6.1 Start, windows, general
// ============================================================================

export const appSnapshot = () => call<K.AppSnapshot>('app_snapshot');
export const languagePack = () => call<K.LanguagePack>('language_pack');
export const languageSet = (code: string) => call<void>('language_set', { code });
export const languagesRefresh = () => call<void>('languages_refresh');
export const uiReady = (window: K.WindowLabel) => call<void>('ui_ready', { window });
export const appQuit = () => call<void>('app_quit');
export const windowShowMain = () => call<void>('window_show_main');
/** Main window and WebView2 background in the theme color (--bg), so space uncovered by a resize does not show through. */
export const windowTheme = (dark: boolean) => call<void>('window_theme', { dark });
export const openFolder = (kind: K.FolderKind) => call<void>('open_folder', { kind });
export const openLink = (kind: K.LinkKind) => call<void>('open_link', { kind });
export const logTail = () => call<string[]>('log_tail');
export const diagnosticsRun = () => call<string>('diagnostics_run');

// ============================================================================
// 6.2 Settings
// ============================================================================

export const settingsSet = <S extends K.SettingKey>(key: S, value: K.Settings[S]) =>
  call<void>('settings_set', { key, value });
export const thresholdsSet = (which: K.ThresholdWhich, kmh: number) =>
  call<void>('thresholds_set', { which, kmh });
export const padStepsCount = (count: 2 | 3 | 4 | 5) => call<void>('pad_steps_count', { count });
export const padStepSet = (index: number, at: number | null, kmh: number | null) =>
  call<void>('pad_step_set', { index, at, kmh });
export const trainingSpeedSet = (index: 0 | 1 | 2 | 3, kmh: number) =>
  call<void>('training_speed_set', { index, kmh });
export const keyCapture = (role: K.KeyRole | null) => call<void>('key_capture', { role });
export const keySet = (role: K.KeyRole, key: K.KeyCapture) => call<K.KeyBinding>('key_set', { role, key });
export const padCaptureStart = () => call<void>('pad_capture_start');
export const padCaptureCancel = () => call<void>('pad_capture_cancel');

// ============================================================================
// 6.3 Control and training
// ============================================================================

/** `keyboard`: the switch was used with Enter or Space (a note in the core log). */
export const controlSet = (on: boolean, keyboard = false) => call<void>('control_set', { on, keyboard });
export const controlToggle = () => call<void>('control_toggle');
export const trainingLevelSet = (level: 0 | 1 | 2 | 3) => call<void>('training_level_set', { level });
export const trainingLevelStep = (step: 1 | -1) => call<void>('training_level_step', { step });
export const trainingStop = () => call<void>('training_stop');

// ============================================================================
// 6.4 Treadmill
// ============================================================================

export const deviceScan = () => call<void>('device_scan');
export const deviceConnect = (address: string, name: string) => call<void>('device_connect', { address, name });
export const deviceDisconnect = () => call<void>('device_disconnect');
export const deviceBeltStop = () => call<void>('device_belt_stop');
export const deviceForget = () => call<void>('device_forget');
export const deviceStatusAction = () => call<void>('device_status_action');
export const modelsRefresh = () => call<void>('models_refresh');
export const modelsFetch = () => call<string>('models_fetch');
export const modelsAddFile = () => call<string | null>('models_add_file');
export const modelsRemove = (id: string) => call<void>('models_remove', { id });

// ============================================================================
// 6.5 People and game profiles
// ============================================================================

export const wizardSeed = (mode: K.WizardMode) => call<K.WizardSeed>('wizard_seed', { mode });
export const nameRandom = () => call<string>('name_random');
export const wizardFinish = (result: K.WizardResult) => call<void>('wizard_finish', { result });
export const personSwitch = (personId: string) => call<void>('person_switch', { personId });
export const personUpdate = (personId: string, patch: K.PersonPatch) => call<void>('person_update', { personId, patch });
export const personRemove = (personId: string) => call<void>('person_remove', { personId });
/** `from` and `keyboard` only go to the core log (where the profile change came from). */
export const profileSwitch = (profileId: string, from: 'main' | 'settings', keyboard = false) =>
  call<void>('profile_switch', { profileId, from, keyboard });
export const gamePick = (kind: K.GamePickKind) => call<K.GamePick | null>('game_pick', { kind });
export const gamePickDiscard = (pickId: string) => call<void>('game_pick_discard', { pickId });
export const profileCreate = (draft: K.ProfileDraft) => call<string>('profile_create', { draft });
export const profileUpdate = (profileId: string, patch: K.ProfilePatch) =>
  call<void>('profile_update', { profileId, patch });
export const profileDuplicate = (profileId: string) => call<string>('profile_duplicate', { profileId });
export const profileRemove = (profileId: string) => call<void>('profile_remove', { profileId });

// ============================================================================
// 6.6 History
// ============================================================================

export const historyQuery = (query: K.HistoryQuery) => call<K.HistoryView>('history_query', { query });
export const historySession = (sessionId: string) => call<K.SessionDetail | null>('history_session', { sessionId });
export const historySessionDelete = (sessionId: string) => call<void>('history_session_delete', { sessionId });
export const historySessionHideOnline = (sessionId: string, hidden: boolean) =>
  call<void>('history_session_hide_online', { sessionId, hidden });

// ============================================================================
// 6.7 Levels and achievements
// ============================================================================

export const levelsRefresh = () => call<void>('levels_refresh');
export const levelsSamplePopup = () => call<void>('levels_sample_popup');

// ============================================================================
// 6.8 Online account (of the selected person)
// ============================================================================

export const accountLogin = (email: string, password: string, newPerson: boolean) =>
  call<K.AccountView>('account_login', { email, password, newPerson });
export const accountRegister = (code: string, email: string, password: string, name: string, newPerson: boolean) =>
  call<K.AccountView>('account_register', { code, email, password, name, newPerson });
export const accountRemindPassword = (email: string) => call<void>('account_remind_password', { email });
export const accountLogout = () => call<void>('account_logout');
export const accountDelete = (password: string) => call<void>('account_delete', { password });
export const accountChangePassword = (oldPassword: string, newPassword: string) =>
  call<void>('account_change_password', { oldPassword, newPassword });
export const accountSendVerification = () => call<K.VerificationResult>('account_send_verification');
export const accountCheckVerified = (force: boolean) => call<boolean>('account_check_verified', { force });
export const accountSetRemember = (on: boolean) => call<void>('account_set_remember', { on });
export const accountSetUpload = (on: boolean) => call<void>('account_set_upload', { on });
export const accountSetVisibility = (value: K.SessionVisibility) => call<void>('account_set_visibility', { value });
export const accountSetLiveStatus = (value: K.LiveStatus) => call<void>('account_set_live_status', { value });
export const accountSetDescription = (text: string) => call<void>('account_set_description', { text });
export const accountSetProfileVisibility = (value: K.ProfileVisibility) =>
  call<void>('account_set_profile_visibility', { value });
export const accountSetGamesVisibility = (value: K.GamesVisibility) =>
  call<void>('account_set_games_visibility', { value });
export const accountRename = (name: string) => call<void>('account_rename', { name });
export const accountAcceptTerms = () => call<void>('account_accept_terms');
export const accountUploadNow = () => call<number>('account_upload_now');
export const accountExportMyData = () => call<string>('account_export_my_data');

// ============================================================================
// 6.9 Online data
// ============================================================================

export const onlineLoad = (tab: K.OnlineTab, force: boolean) => call<void>('online_load', { tab, force });
export const onlineRankingScope = (scope: K.RankingScope) => call<void>('online_ranking_scope', { scope });
export const onlinePeopleSearch = (search: string, page: number) =>
  call<void>('online_people_search', { search, page });
export const onlinePersonOpen = (userId: string) => call<K.OnlinePerson>('online_person_open', { userId });
export const onlineInviteName = (name: string) => call<K.InviteState>('online_invite_name', { name });
export const onlineInviteUser = (userId: string) => call<K.InviteState>('online_invite_user', { userId });
export const onlineInvitationAnswer = (invitationId: string, accept: boolean) =>
  call<void>('online_invitation_answer', { invitationId, accept });
export const onlineInvitationWithdraw = (invitationId: string) =>
  call<void>('online_invitation_withdraw', { invitationId });
export const onlineFriendRemove = (friendId: string) => call<void>('online_friend_remove', { friendId });
export const onlineRegistrationCode = () => call<K.RegistrationCode>('online_registration_code');

// ============================================================================
// 6.10 Data backup
// ============================================================================

export const backupExportSummary = (choice: K.ExportChoice) =>
  call<K.ExportSummary>('backup_export_summary', { choice });
export const backupExport = (choice: K.ExportChoice) => call<K.ExportSummary | null>('backup_export', { choice });
export const backupImportOpen = () => call<K.ImportPreview | null>('backup_import_open');
export const backupImportApply = (choice: K.ImportChoice) => call<K.ImportReport>('backup_import_apply', { choice });
export const backupRestoreLatest = () => call<void>('backup_restore_latest');

// ============================================================================
// 6.11 Reports, 6.12 Updates
// ============================================================================

export const reportSend = (description: string, contact: string, periodS: number) =>
  call<void>('report_send', { description, contact, periodS });
export const reportSave = (description: string, contact: string, periodS: number) =>
  call<string>('report_save', { description, contact, periodS });
export const updateCheck = (install: boolean) => call<void>('update_check', { install });

// ============================================================================
// 6.13 Helper windows (bubble, popup)
// ============================================================================

export const bubbleClick = () => call<void>('bubble_click');
export const bubbleOpen = () => call<void>('bubble_open');
export const bubbleDragStart = () => call<void>('bubble_drag_start');
export const bubbleDragEnd = () => call<void>('bubble_drag_end');
export const popupReady = () => call<K.PopupsView>('popup_ready');
