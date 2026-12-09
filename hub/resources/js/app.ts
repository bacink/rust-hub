import '@bkpsdm/ui-kit/css';
import '../css/hub-portal.css';
import { createInertiaApp, router, type ResolvedComponent } from '@inertiajs/svelte';
import { mount } from 'svelte';
import {
  inertiaProgressConfig,
  setupBkInertia,
  type BkThemePref,
  type InertiaRouterLike,
} from '@bkpsdm/ui-kit-svelte';
import PublicHubLayout from './layouts/PublicHubLayout.svelte';

const initialTheme = (typeof document !== 'undefined'
  ? document.documentElement.getAttribute('data-theme-pref')
  : null) as BkThemePref | null;

setupBkInertia(router as unknown as InertiaRouterLike, {
  initialTheme,
  themeCookie: true,
});

createInertiaApp({
  title: (title) => (title ? `${title} — BKPSDM HUB` : 'BKPSDM HUB'),
  resolve: (name) => {
    const pages = import.meta.glob<ResolvedComponent>('./pages/**/*.svelte', { eager: true });
    const page = pages[`./pages/${name}.svelte`];
    if (!page) {
      throw new Error(`Halaman Inertia "${name}" tidak ditemukan.`);
    }
    return {
      ...page,
      layout: page.layout ?? (PublicHubLayout as unknown as ResolvedComponent['layout']),
    };
  },
  setup({ el, App, props }) {
    if (!el) return;
    mount(App, { target: el, props });
  },
  progress: inertiaProgressConfig,
});
