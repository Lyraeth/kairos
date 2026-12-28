<script setup lang="ts">
import { withBase } from 'vitepress';
import { computed, ref } from 'vue';

import { data as mascots } from './mascots.data';

const guides = [
    {
        goal: 'Your own page',
        title: 'Install it on Linux',
        detail: 'A server and an agent, on one computer',
        link: '/install',
    },
    {
        goal: "A friend's room",
        title: 'Join from Windows or Linux',
        detail: 'Only the agent, and an invite code',
        link: '/rooms#join-a-room',
    },
    {
        goal: 'A room for others',
        title: 'Host it on your server',
        detail: 'One page that only its members can open',
        link: '/rooms#host-a-room',
    },
];

const facts = [
    { label: 'Shows', text: 'Your project, Claude Code or Codex, music, and the focused app' },
    { label: 'Never sends', text: 'File names, window titles, or prompts' },
    { label: 'Private', text: 'Every project and app, until you allow its name' },
    { label: 'Keeps', text: 'Only what is going on now, never a history' },
];

const lines = ['click me if you dare', 'read the docs, I wrote none', 'one more bug, promise', 'it works on my laptop'];

const names = Object.keys(mascots);
const mascot = ref('fox');
const turn = ref(0);
const line = computed(() => lines[turn.value % lines.length]);
const button = ref<HTMLButtonElement>();

function greet() {
    turn.value++;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;

    const hop = [0, -8, -12, -8, 0].map((offset) => ({ transform: `translateY(${offset}px)` }));
    button.value?.animate(hop, { duration: 260, easing: 'steps(2)' });
}
</script>

<template>
    <div class="home">
        <div class="frame">
            <div class="card">
                <i v-for="corner in 4" :key="corner" class="corner" aria-hidden="true" />

                <header class="hero">
                    <p class="bubble" aria-live="polite">
                        {{ line }}
                        <svg viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">
                            <path d="M0 0h8v2h-2v2h-2v2h-2v2h-2z" class="border" />
                            <path d="M1 0h6v1h-2v2h-2v2h-2z" class="card-fill" />
                        </svg>
                    </p>
                    <button ref="button" type="button" class="mascot" aria-label="Greet the mascot" @click="greet">
                        <svg
                            viewBox="0 -2 18 16"
                            shape-rendering="crispEdges"
                            aria-hidden="true"
                            v-html="mascots[mascot].typing"
                        />
                    </button>
                    <div class="intro">
                        <h1>Kairos</h1>
                        <p>A small public page that shows what you are doing right now. You host it yourself.</p>
                        <div class="actions">
                            <a :href="withBase('/install')" class="primary">Get started</a>
                            <a href="https://github.com/Lyraeth/kairos">GitHub</a>
                        </div>
                    </div>
                </header>

                <nav aria-label="Guides">
                    <a v-for="guide in guides" :key="guide.link" :href="withBase(guide.link)" class="row">
                        <span class="label">{{ guide.goal }}</span>
                        <span>{{ guide.title }}<small>{{ guide.detail }}</small></span>
                        <span class="arrow" aria-hidden="true">-&gt;</span>
                    </a>
                </nav>

                <dl>
                    <div v-for="fact in facts" :key="fact.label" class="row">
                        <dt class="label">{{ fact.label }}</dt>
                        <dd>{{ fact.text }}</dd>
                    </div>
                </dl>

                <div class="mascots" role="group" aria-label="Choose a mascot">
                    <button
                        v-for="name in names"
                        :key="name"
                        type="button"
                        :aria-pressed="name === mascot"
                        @click="mascot = name"
                    >
                        <svg
                            viewBox="0 -2 18 16"
                            shape-rendering="crispEdges"
                            aria-hidden="true"
                            v-html="mascots[name].idle"
                        />
                        {{ name }}
                    </button>
                </div>
            </div>

            <footer>
                <span>MIT license</span>
                <a href="https://github.com/Lyraeth/kairos/issues">feedback</a>
            </footer>
        </div>
    </div>
</template>

<style scoped>
.home {
    display: flex;
    min-height: calc(100dvh - var(--vp-nav-height));
    padding: 0 1rem;
    font-size: 0.875rem;
    line-height: 1.45;
}

.frame {
    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 48rem;
    margin: 0 auto;
    padding-top: 2.5rem;
    border: solid var(--kairos-border);
    border-width: 0 1px;
}

.card {
    position: relative;
    border: solid var(--kairos-border);
    border-width: 1px 0;
    background: var(--kairos-card);
}

.corner {
    position: absolute;
    width: 7px;
    height: 7px;
    border: 1px solid var(--kairos-border);
    background: var(--kairos-background);
}

.corner:nth-of-type(odd) {
    left: -4px;
}

.corner:nth-of-type(even) {
    right: -4px;
}

.corner:nth-of-type(-n + 2) {
    top: -4px;
}

.corner:nth-of-type(n + 3) {
    bottom: -4px;
}

.hero {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 1rem 1.25rem;
    padding: 1.25rem;
}

.bubble {
    position: relative;
    grid-column: 1 / -1;
    justify-self: start;
    padding: 0.375rem 0.75rem;
    border: 1px solid var(--kairos-border);
    font-size: 0.75rem;
}

.bubble svg {
    position: absolute;
    top: 100%;
    left: 1.5rem;
    width: 0.5rem;
    margin-top: -1px;
}

.border {
    fill: var(--kairos-border);
}

.card-fill {
    fill: var(--kairos-card);
}

.mascot {
    width: 6rem;
}

h1 {
    font: 500 2.5rem/1 var(--kairos-pixel);
}

.intro p {
    margin: 0.75rem 0 1.25rem;
    color: var(--kairos-muted);
    text-wrap: pretty;
}

.actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
}

.actions a {
    padding: 0.5rem 0.875rem;
    border: 1px solid var(--kairos-control);
}

.actions a:hover {
    border-color: var(--kairos-foreground);
}

.actions .primary {
    border-color: var(--kairos-primary);
    color: var(--kairos-primary);
}

.row {
    display: grid;
    grid-template-columns: 6.5rem 1fr auto;
    gap: 0.75rem;
    padding: 1rem 1.25rem;
    border-top: 1px solid var(--kairos-border);
}

.label,
small,
.arrow {
    color: var(--kairos-muted);
}

small {
    display: block;
    font-size: inherit;
}

dl,
dd {
    margin: 0;
}

a.row:hover {
    background: var(--kairos-background);
}

a.row:hover .arrow {
    color: var(--kairos-primary);
}

/* The lines between them are the grid's own background showing through. */
.mascots {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 1px;
    border-top: 1px solid var(--kairos-border);
    background: var(--kairos-border);
}

.mascots button {
    display: grid;
    justify-items: center;
    gap: 0.5rem;
    min-width: 0;
    padding: 1rem 0.25rem 0.75rem;
    background: var(--kairos-card);
    color: var(--kairos-muted);
    font-size: 0.75rem;
}

.mascots button:hover {
    background: var(--kairos-background);
}

.mascots button[aria-pressed='true'] {
    color: var(--kairos-primary);
}

.mascots svg {
    width: 2.25rem;
}

footer {
    display: flex;
    justify-content: space-between;
    padding: 0.75rem 1.25rem 2.5rem;
    color: var(--kairos-muted);
    font-size: 0.75rem;
}

footer a {
    text-decoration: underline;
    text-decoration-color: var(--kairos-border);
    text-underline-offset: 4px;
}

footer a:hover {
    color: var(--kairos-foreground);
}

:is(a, button):focus-visible {
    outline: 2px solid var(--kairos-primary);
    outline-offset: 2px;
}

:is(.row, .mascots button):focus-visible {
    outline-offset: -2px;
}

svg :deep(.foreground) {
    fill: var(--kairos-foreground);
}

svg :deep(.card) {
    fill: var(--kairos-card);
}

svg :deep(.muted-foreground) {
    fill: var(--kairos-muted);
}

svg :deep(.primary) {
    fill: var(--kairos-primary);
}

svg :deep(.gold) {
    fill: var(--kairos-gold);
}

svg :deep(.frame-b) {
    opacity: 0;
}

@media (prefers-reduced-motion: no-preference) {
    svg :deep(.frame-a) {
        animation: frame-a 1s step-end infinite;
    }

    svg :deep(.frame-b) {
        animation: frame-b 1s step-end infinite;
    }
}

@keyframes frame-a {
    50% {
        opacity: 0;
    }
}

@keyframes frame-b {
    0% {
        opacity: 0;
    }

    50% {
        opacity: 1;
    }
}

@media (min-width: 640px) {
    .home {
        padding: 0 2rem;
    }

    .hero {
        gap: 1rem 2rem;
        padding: 2rem;
    }

    .mascot {
        width: 9rem;
    }

    h1 {
        font-size: 3.5rem;
    }

    .row {
        grid-template-columns: 10.25rem 1fr auto;
        padding-inline: 2rem;
    }

    footer {
        padding-inline: 2rem;
    }
}
</style>
