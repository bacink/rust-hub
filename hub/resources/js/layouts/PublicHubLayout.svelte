<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Link, page } from '@inertiajs/svelte';
  import { BkIcon, BkThemeToggle, BkToastHost, extractFlash } from '@bkpsdm/ui-kit-svelte';
  import type { HubPageSharedProps } from '../types/hub';

  interface Props {
    children?: Snippet;
  }

  let { children }: Props = $props();
  let mobileMenuOpen = $state(false);

  const shared = $derived(($page.props ?? {}) as HubPageSharedProps);
  const currentUrl = $derived(($page.url ?? shared.current_path ?? '/').split('?')[0]);
  const flash = $derived(extractFlash(shared));
  const brandName = $derived(shared.ui_kit?.brand?.name ?? 'BKPSDM HUB');
  const brandSub = $derived(shared.ui_kit?.brand?.sub ?? 'BKPSDM Kabupaten Karawang');
  const health = $derived(shared.system_health);
  const isDbHealthy = $derived(health ? health.database === 'ok' : true);

  function isActivePath(prefix: string): boolean {
    if (prefix === '/') return currentUrl === '/';
    return currentUrl.startsWith(prefix);
  }
</script>

<div class="bk-hub-shell">
  <header class="bk-hub-topbar">
    <div class="bk-hub-container">
      <div class="bk-hub-topbar-inner">
        <Link href="/" class="bk-hub-brand">
          <span class="bk-hub-brand-mark" aria-hidden="true">
            <BkIcon name="layers" />
          </span>
          <span class="bk-hub-brand-text">
            <span class="bk-hub-brand-title bk-truncate">{brandName}</span>
            <span class="bk-hub-brand-sub bk-truncate">{brandSub}</span>
          </span>
        </Link>

        <nav class="bk-hub-nav" aria-label="Navigasi utama">
          <Link href="/" class={['bk-hub-nav-link', isActivePath('/') ? 'is-active' : ''].join(' ')}>
            <BkIcon name="home" />
            <span>Ringkasan</span>
          </Link>
          <Link
            href="/integrasi"
            class={['bk-hub-nav-link', isActivePath('/integrasi') ? 'is-active' : ''].join(' ')}
          >
            <BkIcon name="activity" />
            <span>Integrasi</span>
          </Link>
          <Link
            href="/aplikasi"
            class={['bk-hub-nav-link', isActivePath('/aplikasi') ? 'is-active' : ''].join(' ')}
          >
            <BkIcon name="grid" />
            <span>Aplikasi</span>
          </Link>
        </nav>

        <div class="bk-hub-topbar-actions">
          <span class="bk-hub-health-pill" title="Status kesiapan basis data PostgreSQL">
            <span class={['bk-hub-health-dot', !isDbHealthy ? 'is-error' : ''].join(' ')}></span>
            <span class="bk-hub-mono">{isDbHealthy ? 'DB OK' : 'DB Gangguan'}</span>
          </span>

          <BkThemeToggle cookie={true} />

          <Link href="/masuk" class="bk-btn bk-btn-primary bk-btn-sm">
            <BkIcon name="lock" />
            <span>Masuk SSO</span>
          </Link>

          <button
            type="button"
            class="bk-icon-btn bk-hub-mobile-toggle"
            aria-label={mobileMenuOpen ? 'Tutup navigasi' : 'Buka navigasi'}
            aria-expanded={mobileMenuOpen}
            onclick={() => {
              mobileMenuOpen = !mobileMenuOpen;
            }}
          >
            <BkIcon name={mobileMenuOpen ? 'x' : 'menu'} />
          </button>
        </div>
      </div>

      {#if mobileMenuOpen}
        <div class="bk-hub-mobile-drawer">
          <nav class="bk-hub-mobile-nav" aria-label="Navigasi seluler">
            <Link
              href="/"
              class={['bk-hub-nav-link', isActivePath('/') ? 'is-active' : ''].join(' ')}
              onclick={() => {
                mobileMenuOpen = false;
              }}
            >
              <BkIcon name="home" />
              <span>Ringkasan HUB</span>
            </Link>
            <Link
              href="/integrasi"
              class={['bk-hub-nav-link', isActivePath('/integrasi') ? 'is-active' : ''].join(' ')}
              onclick={() => {
                mobileMenuOpen = false;
              }}
            >
              <BkIcon name="activity" />
              <span>Integrasi Layanan</span>
            </Link>
            <Link
              href="/aplikasi"
              class={['bk-hub-nav-link', isActivePath('/aplikasi') ? 'is-active' : ''].join(' ')}
              onclick={() => {
                mobileMenuOpen = false;
              }}
            >
              <BkIcon name="grid" />
              <span>Aplikasi Pengguna HUB</span>
            </Link>
          </nav>
        </div>
      {/if}
    </div>
  </header>

  <main class="bk-hub-main">
    <div class="bk-hub-container">
      {@render children?.()}
    </div>
  </main>

  <footer class="bk-hub-footer">
    <div class="bk-hub-container">
      <div class="bk-hub-footer-inner">
        <span>
          BKPSDM Kabupaten Karawang &middot; Platform Integrasi Pusat
          <span class="bk-hub-mono">v{health?.version ?? '0.1.0'}</span>
        </span>
        <div class="bk-hub-footer-links">
          <a href="/api/v1/health" class="bk-hub-text-link bk-hub-mono" target="_blank" rel="noreferrer">
            /api/v1/health
          </a>
          <Link href="/masuk" class="bk-hub-text-link">Portal Admin SSO</Link>
        </div>
      </div>
    </div>
  </footer>
</div>

<BkToastHost {flash} />
