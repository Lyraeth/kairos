import '@fontsource-variable/jetbrains-mono';
import '@fontsource/pixelify-sans/500.css';
import type { Theme } from 'vitepress';
import DefaultTheme from 'vitepress/theme-without-fonts';

import Home from './Home.vue';
import './style.css';

export default {
    extends: DefaultTheme,
    enhanceApp({ app }) {
        app.component('Home', Home);
    },
} satisfies Theme;
