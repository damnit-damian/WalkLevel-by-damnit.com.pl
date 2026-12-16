// Screen registry: route -> component from src/screens/. A new screen is a new file plus an entry
// here (and an entry in tests-ui/screens.ts, so the "nothing sticks out" test checks it).
import type { Component } from 'svelte';
import type { ScreenProps, ScreenRoute } from '../lib/state.svelte';
import type { TextKey } from '../lib/texts';

import MainScreen from './main-screen.svelte';
import SettingsScreen from './settings-screen.svelte';
import HistoryScreen from './history-screen.svelte';
import AchievementsScreen from './achievements-screen.svelte';
import TrailScreen from './trail-screen.svelte';
import OnlineScreen from './online-screen.svelte';
import UserProfileScreen from './user-profile-screen.svelte';
import ReportScreen from './report-screen.svelte';
import LogScreen from './log-screen.svelte';
import BackupExportScreen from './backup-export-screen.svelte';
import BackupImportScreen from './backup-import-screen.svelte';
import ModelsScreen from './models-screen.svelte';
import WizardScreen from './wizard-screen.svelte';
import DevicesScreen from './devices-screen.svelte';
import GameProfileScreen from './game-profile-screen.svelte';
import PersonEditScreen from './person-edit-screen.svelte';
import SessionScreen from './session-screen.svelte';
import SignInScreen from './sign-in-screen.svelte';
import ComponentGallery from '../dev/component-gallery.svelte';

export interface ScreenEntry {
  component: Component<ScreenProps>;
  /** Screen name (key from docs/texts.md) for the screen list in the preview. */
  name: TextKey;
}

export const SCREENS: Record<ScreenRoute, ScreenEntry> = {
  main: { component: MainScreen, name: 'app.name' },
  settings: { component: SettingsScreen, name: 'settings.title' },
  history: { component: HistoryScreen, name: 'history.title' },
  achievements: { component: AchievementsScreen, name: 'leveling.title' },
  trail: { component: TrailScreen, name: 'trail.title' },
  online: { component: OnlineScreen, name: 'online.title-generic' },
  onlinePerson: { component: UserProfileScreen, name: 'online-profile.title' },
  report: { component: ReportScreen, name: 'report.title' },
  log: { component: LogScreen, name: 'log.title' },
  export: { component: BackupExportScreen, name: 'backup.export.title' },
  import: { component: BackupImportScreen, name: 'backup.import.title' },
  models: { component: ModelsScreen, name: 'models.title' },
  wizard: { component: WizardScreen, name: 'wizard.name.title' },
  devices: { component: DevicesScreen, name: 'treadmill.list.title' },
  profile: { component: GameProfileScreen, name: 'profile.title-edit' },
  profileNew: { component: GameProfileScreen, name: 'profile.title-new' },
  person: { component: PersonEditScreen, name: 'person.edit.title' },
  session: { component: SessionScreen, name: 'session.title' },
  account: { component: SignInScreen, name: 'account.sign-in.title' },
  gallery: { component: ComponentGallery, name: 'app.name' },
};
