// Rejestr ekranów: trasa -> komponent z src/screens/. Nowy ekran = nowy plik + wpis tutaj
// (+ wpis w tests-ui/screens.ts, żeby test „nic nie wystaje” go sprawdzał).
import type { Component } from 'svelte';
import type { PropsEkranu, Trasa } from '../lib/state.svelte';
import type { Klucz } from '../lib/texts';

import Glowny from './main-screen.svelte';
import Ustawienia from './settings-screen.svelte';
import Historia from './history-screen.svelte';
import Osiagniecia from './achievements-screen.svelte';
import Szlak from './trail-screen.svelte';
import KontoOnline from './online-screen.svelte';
import ProfilOsoby from './user-profile-screen.svelte';
import ZglosProblem from './report-screen.svelte';
import Dziennik from './log-screen.svelte';
import KopiaDanych from './backup-export-screen.svelte';
import WczytanieKopii from './backup-import-screen.svelte';
import ObslugiwaneBieznie from './models-screen.svelte';
import Kreator from './wizard-screen.svelte';
import WyborBiezni from './devices-screen.svelte';
import ProfilGry from './game-profile-screen.svelte';
import EdycjaOsoby from './person-edit-screen.svelte';
import Sesja from './session-screen.svelte';
import Logowanie from './sign-in-screen.svelte';
import Wzornik from '../dev/component-gallery.svelte';

export interface Ekran {
  komponent: Component<PropsEkranu>;
  /** Nazwa ekranu (klucz z docs/texts.md) - lista ekranów w podglądzie. */
  nazwa: Klucz;
}

export const EKRANY: Record<Trasa, Ekran> = {
  main: { komponent: Glowny, nazwa: 'app.name' },
  settings: { komponent: Ustawienia, nazwa: 'settings.title' },
  history: { komponent: Historia, nazwa: 'history.title' },
  achievements: { komponent: Osiagniecia, nazwa: 'leveling.title' },
  trail: { komponent: Szlak, nazwa: 'trail.title' },
  online: { komponent: KontoOnline, nazwa: 'online.title-generic' },
  onlinePerson: { komponent: ProfilOsoby, nazwa: 'online-profile.title' },
  report: { komponent: ZglosProblem, nazwa: 'report.title' },
  log: { komponent: Dziennik, nazwa: 'log.title' },
  export: { komponent: KopiaDanych, nazwa: 'backup.export.title' },
  import: { komponent: WczytanieKopii, nazwa: 'backup.import.title' },
  models: { komponent: ObslugiwaneBieznie, nazwa: 'models.title' },
  wizard: { komponent: Kreator, nazwa: 'wizard.name.title' },
  devices: { komponent: WyborBiezni, nazwa: 'treadmill.list.title' },
  profile: { komponent: ProfilGry, nazwa: 'profile.title-edit' },
  profileNew: { komponent: ProfilGry, nazwa: 'profile.title-new' },
  person: { komponent: EdycjaOsoby, nazwa: 'person.edit.title' },
  session: { komponent: Sesja, nazwa: 'session.title' },
  account: { komponent: Logowanie, nazwa: 'account.sign-in.title' },
  wzornik: { komponent: Wzornik, nazwa: 'app.name' },
};
