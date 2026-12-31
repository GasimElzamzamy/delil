import { ref, onMounted, onUnmounted } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';

export type ThemeMode = 'system' | 'light' | 'dark';

const theme = ref<ThemeMode>((localStorage.getItem('delil-theme') as ThemeMode) || 'system');
const activeTheme = ref<'light' | 'dark'>('dark');

let mediaQuery: MediaQueryList | null = null;

function applyTheme() {
    let target: 'light' | 'dark' = 'dark';
    if (theme.value === 'system') {
        target = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    } else {
        target = theme.value;
    }
    activeTheme.value = target;
    document.documentElement.setAttribute('data-theme', target);

    // Sync the native Windows title bar
    getCurrentWindow()
        .setTheme(theme.value === 'system' ? null : target)
        .catch(() => { });
}

export function useTheme() {
    function setTheme(mode: ThemeMode) {
        theme.value = mode;
        localStorage.setItem('delil-theme', mode);
        applyTheme();
    }

    const handleSystemChange = () => {
        if (theme.value === 'system') applyTheme();
    };

    onMounted(() => {
        mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
        mediaQuery.addEventListener('change', handleSystemChange);
        applyTheme();
    });

    onUnmounted(() => {
        if (mediaQuery) mediaQuery.removeEventListener('change', handleSystemChange);
    });

    return {
        theme,
        activeTheme,
        setTheme,
    };
}