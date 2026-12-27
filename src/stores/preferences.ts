import { computed, ref, watch } from 'vue';
import { defineStore } from 'pinia';
import { messages, type LocaleCode } from '@/i18n/messages';

export type ThemeMode = 'light' | 'dark';

const STORAGE_THEME = 'taskstracer.pref.theme';
const STORAGE_LOCALE = 'taskstracer.pref.locale';
const STORAGE_SIDEBAR = 'taskstracer.pref.sidebarCollapsed';
const STORAGE_USER = 'taskstracer.pref.currentUserId';

export const usePreferencesStore = defineStore('preferences', () => {
  const initialTheme = (): ThemeMode => {
    const saved = localStorage.getItem(STORAGE_THEME) as ThemeMode | null;
    if (saved === 'light' || saved === 'dark') return saved;
    return window.matchMedia?.('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  };

  const initialLocale = (): LocaleCode => {
    const saved = localStorage.getItem(STORAGE_LOCALE) as LocaleCode | null;
    if (saved === 'zh-CN' || saved === 'en-US') return saved;
    return 'zh-CN';
  };

  const theme = ref<ThemeMode>(initialTheme());
  const locale = ref<LocaleCode>(initialLocale());
  const sidebarCollapsed = ref<boolean>(localStorage.getItem(STORAGE_SIDEBAR) === '1');
  const currentUserId = ref<string>(localStorage.getItem(STORAGE_USER) || 'u-1');

  const applyDomTheme = (mode: ThemeMode) => {
    document.documentElement.classList.toggle('dark', mode === 'dark');
  };

  applyDomTheme(theme.value);

  watch(theme, (val) => {
    localStorage.setItem(STORAGE_THEME, val);
    applyDomTheme(val);
  });

  watch(locale, (val) => {
    localStorage.setItem(STORAGE_LOCALE, val);
    document.documentElement.lang = val;
  });

  watch(sidebarCollapsed, (val) => {
    localStorage.setItem(STORAGE_SIDEBAR, val ? '1' : '0');
  });

  watch(currentUserId, (val) => {
    localStorage.setItem(STORAGE_USER, val);
  });

  const t = computed(() => messages[locale.value]);

  function toggleTheme() {
    theme.value = theme.value === 'dark' ? 'light' : 'dark';
  }

  function toggleLocale() {
    locale.value = locale.value === 'zh-CN' ? 'en-US' : 'zh-CN';
  }

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
  }

  function roleLabel(role: string): string {
    const map = t.value.settings.memberRoles as Record<string, string>;
    return map[role] || role;
  }

  return {
    theme,
    locale,
    sidebarCollapsed,
    currentUserId,
    t,
    roleLabel,
    toggleTheme,
    toggleLocale,
    toggleSidebar,
  };
});
