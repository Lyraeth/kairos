import {
    siC,
    siCplusplus,
    siCss,
    siDart,
    siDocker,
    siDotnet,
    siElixir,
    siGnubash,
    siGo,
    siHtml5,
    siJavascript,
    siJson,
    siKotlin,
    siLaravel,
    siLua,
    siMarkdown,
    siOpenjdk,
    siPhp,
    siPython,
    siRuby,
    siRust,
    siSass,
    siSvelte,
    siSwift,
    siToml,
    siTypescript,
    siVuedotjs,
    siYaml,
    siZig,
} from 'simple-icons';

/** Languages by the identifier editors give them. */
const languages: Record<string, { name: string; icon: { path: string } }> = {
    blade: { name: 'Blade', icon: siLaravel },
    c: { name: 'C', icon: siC },
    cpp: { name: 'C++', icon: siCplusplus },
    csharp: { name: 'C#', icon: siDotnet },
    css: { name: 'CSS', icon: siCss },
    dart: { name: 'Dart', icon: siDart },
    dockerfile: { name: 'Docker', icon: siDocker },
    elixir: { name: 'Elixir', icon: siElixir },
    go: { name: 'Go', icon: siGo },
    html: { name: 'HTML', icon: siHtml5 },
    java: { name: 'Java', icon: siOpenjdk },
    javascript: { name: 'JavaScript', icon: siJavascript },
    javascriptreact: { name: 'JavaScript', icon: siJavascript },
    json: { name: 'JSON', icon: siJson },
    jsonc: { name: 'JSON', icon: siJson },
    kotlin: { name: 'Kotlin', icon: siKotlin },
    lua: { name: 'Lua', icon: siLua },
    markdown: { name: 'Markdown', icon: siMarkdown },
    php: { name: 'PHP', icon: siPhp },
    python: { name: 'Python', icon: siPython },
    ruby: { name: 'Ruby', icon: siRuby },
    rust: { name: 'Rust', icon: siRust },
    scss: { name: 'Sass', icon: siSass },
    shellscript: { name: 'Shell', icon: siGnubash },
    svelte: { name: 'Svelte', icon: siSvelte },
    swift: { name: 'Swift', icon: siSwift },
    toml: { name: 'TOML', icon: siToml },
    typescript: { name: 'TypeScript', icon: siTypescript },
    typescriptreact: { name: 'TypeScript', icon: siTypescript },
    vue: { name: 'Vue', icon: siVuedotjs },
    yaml: { name: 'YAML', icon: siYaml },
    zig: { name: 'Zig', icon: siZig },
};

export function languageName(id: string | null) {
    return id ? languages[id]?.name : undefined;
}

export function LanguageIcon({ id, className }: { id: string | null; className?: string }) {
    const language = id ? languages[id] : undefined;

    if (!language) return null;

    return (
        <svg viewBox="0 0 24 24" aria-hidden="true" className={className}>
            <path d={language.icon.path} fill="currentColor" />
        </svg>
    );
}
