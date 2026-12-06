import '@fontsource/ibm-plex-sans/400.css';
import '@fontsource/ibm-plex-sans/500.css';
import '@fontsource/ibm-plex-sans/600.css';
import '@fontsource/ibm-plex-sans/700.css';
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { applySavedTheme } from '@/layouts/AppLayout';

if (typeof document !== 'undefined') {
    applySavedTheme();
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#1f5fa8',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
