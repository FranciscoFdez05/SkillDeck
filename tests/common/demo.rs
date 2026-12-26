//! Skills de ejemplo para las pruebas y las capturas del README.

pub const SPANISH: &[(&str, &str)] = &[
    (
        "home/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Redacta el registro de cambios a partir de los commits desde la última etiqueta. Úsala antes de publicar una versión.\nargument-hint: \"[X.Y.Z]\"\n---\n\n# Registro de cambios\n\n1. Busca la última etiqueta con `git describe --tags`.\n2. Agrupa los commits: novedades, mejoras y correcciones.\n3. Escribe en `CHANGELOG.md`, con lo más reciente arriba.\n\nNo inventes cambios que no estén en los commits.\n",
    ),
    (
        "home/.claude/skills/revisar-textos/SKILL.md",
        "---\nname: revisar-textos\ndescription: Corrige ortografía y claridad en documentos en español sin cambiar el tono del autor.\nallowed-tools: Read Edit\n---\n\n# Revisar textos\n\n- Señala las dudas en lugar de adivinar.\n- Respeta los nombres propios y el código.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Registro de cambios propio de la tienda, con enlaces a cada incidencia.\n---\n\n# Cambios de la tienda\n\nUsa el formato de `docs/cambios.md`.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/pruebas-e2e/SKILL.md",
        "---\nname: pruebas-e2e\ndescription: Ejecuta las pruebas de extremo a extremo y resume los fallos con su captura.\n---\n\n# Pruebas\n\nEjecuta `npm run e2e`.\n",
    ),
    ("home/.claude/commands/git/ramas.md", "Lista las ramas ya fusionadas y propone cuáles borrar.\n"),
];

pub const ENGLISH: &[(&str, &str)] = &[
    (
        "home/.claude/skills/changelog/SKILL.md",
        "---\nname: changelog\ndescription: Writes the changelog from the commits since the last tag. Use it before publishing a version.\nargument-hint: \"[X.Y.Z]\"\n---\n\n# Changelog\n\n1. Find the last tag with `git describe --tags`.\n2. Group the commits: new, improved and fixed.\n3. Write to `CHANGELOG.md`, newest first.\n",
    ),
    (
        "home/.claude/skills/proofread/SKILL.md",
        "---\nname: proofread\ndescription: Fixes spelling and clarity in documents without changing the author's tone.\nallowed-tools: Read Edit\n---\n\n# Proofread\n\n- Point out doubts instead of guessing.\n- Leave names and code untouched.\n",
    ),
    (
        "home/proyectos/tienda-web/.claude/skills/e2e-tests/SKILL.md",
        "---\nname: e2e-tests\ndescription: Runs the end-to-end tests and sums up the failures with their screenshots.\n---\n\n# Tests\n\nRun `npm run e2e`.\n",
    ),
    ("home/.claude/commands/git/branches.md", "List merged branches and suggest which ones to delete.\n"),
];
