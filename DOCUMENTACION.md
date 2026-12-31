# Documentación de SkillDeck

[English](DOCUMENTATION.en.md) · [README](README.md) · [Historial de cambios](CHANGELOG.md)

Cómo está hecho SkillDeck 1.1.0 por dentro: arquitectura, formatos de datos, compilación, pruebas y publicación. Para instalarlo y usarlo, empieza por el [README](README.md).

- [Arquitectura](#arquitectura)
- [Arranque y configuración](#arranque-y-configuración)
- [Cómo funciona cada parte](#cómo-funciona-cada-parte)
- [Uso de Claude Code](#uso-de-claude-code)
- [Actualizaciones](#actualizaciones)
- [Datos que guarda](#datos-que-guarda)
- [Compilación](#compilación)
- [Pruebas](#pruebas)
- [Publicar una versión](#publicar-una-versión)

## Arquitectura

SkillDeck es un solo ejecutable de Windows escrito en Rust, con interfaz de [egui](https://github.com/emilk/egui) (`eframe`, dibujada con OpenGL). El código se divide en dos capas:

- `core`: la lógica, sin interfaz. Recibe siempre sus carpetas como parámetro.
- `ui`: la interfaz. Las vistas y los diálogos solo dibujan y devuelven la acción elegida; `ui/app` la ejecuta.

### Carpetas

| Ruta | Contenido |
|---|---|
| `src/main.rs` | Abre la ventana |
| `src/cli.rs` | Argumentos y carpetas de arranque |
| `src/core/skill/` | Qué es una skill: cabecera, nombres, preferencia, revisión y plantillas |
| `src/core/claude/` | Lo que se lee y escribe en la configuración de Claude Code |
| `src/core/storage/` | Archivos, copias de seguridad, ajustes, etiquetas y favoritas |
| `src/core/workspace/` | Acciones del usuario, que combinan lo anterior |
| `src/core/package/` | Skills en `.zip`, con sus comprobaciones |
| `src/core/cleanup.rs`, `diff.rs`, `update.rs` | Limpieza, diferencias entre textos y búsqueda e instalación de versiones nuevas |
| `src/ui/app/` | Estado de la aplicación y acciones de cada pantalla |
| `src/ui/views/` | Pantallas: lista, editor y «Configurar Claude» |
| `src/ui/dialogs/` | Ventanas modales |
| `src/ui/components/` | Controles, iconos, Markdown y vista de diferencias |
| `src/ui/i18n/` | Textos en español e inglés. Si falta uno, no compila |
| `src/ui/theme/` | Colores y fuentes |
| `tests/` | Pruebas de integración y de interfaz |
| `installer/` | Instalador de Inno Setup |
| `scripts/` | Empaquetado, notas de la release y licencias de terceros |
| `assets/` | Logo, icono y capturas |

## Arranque y configuración

### Argumentos y variables

| Opción | Efecto | Valor por defecto |
|---|---|---|
| `--claude-dir <carpeta>` | Carpeta de Claude Code | `CLAUDE_CONFIG_DIR` o, si no está, `~/.claude` |
| `--data-dir <carpeta>` | Carpeta de datos de SkillDeck | `%LOCALAPPDATA%\SkillDeck`, o `data` junto al `.exe` en la versión portable |

Los argumentos mandan sobre las variables. La versión portable es el mismo programa compilado con la característica `portable` de Cargo.

### Ajustes de SkillDeck

Se guardan en `config.json`, dentro de la carpeta de datos:

| Campo | Valores | Por defecto |
|---|---|---|
| `language` | `spanish`, `english` | `english` si Windows está en un idioma distinto del español; `spanish` en otro caso |
| `theme` | `light`, `dark` | `light` |
| `sortOrder` | `name`, `newest`, `mostUsed`, `mostTokens` | `name` |
| `projects` | Lista de carpetas raíz | Vacía |
| `marks` | Favorita y etiquetas de cada skill, por su identificador | Vacío |
| `blocks` | Bloques propios, con `title` y `text` | Vacía |

El identificador de una skill es `origen|tipo|clave`, por ejemplo `personal|skill|changelog`. En las de proyecto, el origen incluye la ruta. Una etiqueta admite 30 caracteres. Si `config.json` está dañado, se aparta como `config.json.bad` y se empieza con los valores por defecto.

### Ajustes de Claude Code

**Configurar Claude > Ajustes** cambia el `settings.json` personal:

| Ajuste | Campo | Por defecto |
|---|---|---|
| Dejar que Claude guarde notas por su cuenta | `autoMemoryEnabled` | Activado |
| Idioma de las respuestas | `language` | Sin definir |
| Estilo | `outputStyle` | Sin definir |
| Esfuerzo | `effortLevel` | Sin definir |
| Firmar los commits y las pull requests como Claude | `attribution` | Activado |

Los ajustes propios de un proyecto tienen preferencia y los cambios valen desde la próxima sesión.

## Cómo funciona cada parte

### Búsqueda de skills

| Origen | Dónde se busca | Se puede cambiar |
|---|---|---|
| Personal | `~/.claude/skills/*/SKILL.md` y `~/.claude/commands/**/*.md` | Sí |
| Proyecto | Las mismas carpetas dentro de `<proyecto>/.claude` | Sí |
| claude.ai | `~/.claude/skills/synced/<cuenta>/*` | No |
| Plugin | Carpetas que indica `plugins/installed_plugins.json` y `plugins/synced` | No |
| Integrada | Se le pide la lista a Claude Code | No |

La lista se vuelve a leer al pulsar `F5` y al volver a la ventana. Las integradas, solo al abrir el programa y con `F5`.

Una skill que es un enlace a otra carpeta se puede editar, pero no mover, renombrar ni borrar.

### Nombres repetidos

1. Una skill tiene preferencia sobre un comando.
2. Entre dos del mismo tipo, la personal tiene preferencia sobre la de proyecto.
3. En el mismo nivel, la documentación de Claude Code no lo define y SkillDeck lo indica así.

Las de plugins y claude.ai llevan prefijo y no entran en conflicto. Si una skill personal activa se llama igual que una integrada, esta deja de mostrarse.

### Activar y desactivar

Se escribe `"off"` en el objeto `skillOverrides`, con la clave de la skill:

- Personales: en `~/.claude/settings.json`.
- De proyecto: en `<proyecto>/.claude/settings.local.json`.

El cambio se hace sobre el texto del archivo, sin reformatear el resto. Si el JSON no es válido, no se toca.

### Nombres

De 1 a 64 caracteres: minúsculas sin acento, números y guiones, sin guion al principio ni al final. No se admiten los nombres de dispositivo de Windows (`con`, `nul`, `com1`...) ni `ship`, `ship-local`, `steward`, `synced` y `anthropic-skills`, que usa Claude Code.

### Editor

- Al cambiar un campo solo se modifican sus líneas. Los campos desconocidos se conservan.
- Se respetan los finales de línea del archivo original.
- Si el archivo ha cambiado en el disco desde que se abrió, pregunta antes de reemplazarlo.
- Plantillas para skills nuevas: en blanco, tarea que lanzo yo, normas o consulta, e investigación aparte.

### Revisión automática

| Nivel | Qué detecta |
|---|---|
| Error | Cabecera YAML no válida |
| Aviso | Falta la descripción o tiene menos de 6 palabras |
| Aviso | Descripción y `when_to_use` suman más de 1536 caracteres |
| Aviso | Más de 500 líneas |
| Aviso | Archivos mencionados que no existen |
| Aviso | Valores no válidos en `effort`, `context`, `shell` y campos de sí o no |
| Aviso | Permiso para cualquier orden en `allowed-tools`, como `Bash` o `Bash(*)` |
| Aviso | Claude puede lanzarla por su cuenta y publica, despliega o borra algo, como `git push` |
| Consejo | La descripción no dice cuándo usarla |
| Consejo | Campos que Claude Code no conoce |

### Importar y exportar

Un archivo se lee entero en memoria y se revisa antes de escribir nada. Lo que se enseña es lo que se importa.

| Límite | Una skill | Copia completa |
|---|---|---|
| Tamaño | 50 MB | 500 MB |
| Archivos | 1000 | 20 000 |
| Carpetas de profundidad | 12 | 40 |
| Longitud de una ruta | 180 caracteres | 400 caracteres |

Se rechaza el `.zip` entero si está cifrado, tiene enlaces, rutas repetidas o rutas que saldrían de su carpeta o que Windows no admite. El `.zip` debe contener una sola skill; lo que haya fuera de su carpeta se enseña y no se importa.

Antes de importar se avisa de órdenes que se ejecutan al cargar la skill (`` !`orden` `` y bloques ` ```! `), hooks, archivos de plugin, permisos, cabeceras ilegibles, scripts y programas.

Al exportar no se incluye el historial de Git de la carpeta. Un comando se exporta como skill. Una skill con enlaces internos no se puede exportar.

### Usos y tokens

Salen de los registros `.jsonl` de `~/.claude/projects`. Su formato no está documentado: si aparece un uso que no se entiende, se muestra «Sin datos de uso» y no una cifra aproximada.

Los tokens son los de cada respuesta que Claude Code atribuye a la skill (`attributionSkill`), desde que se activa hasta tu siguiente mensaje. El total suma el texto nuevo, lo releído de la caché y lo que escribe Claude. No incluye los subagentes.

Lo leído se guarda en `usage.json`, así que el recuento se conserva cuando Claude Code borra sus registros.

### Limpieza

| Motivo | Criterio |
|---|---|
| Sin uso | Ningún uso en 60 días, o desde el primer registro si hay menos. Con menos de 7 días de registros no se propone. No cuenta las creadas o cambiadas en ese tiempo |
| Con fallos | Cabecera no válida, falta la descripción, faltan archivos o hay valores no válidos |
| Nombre repetido | Se usa otra en su lugar, o no se sabe cuál de las dos |
| Gasto alto | Un millón de tokens o más de media por uso |

Solo salen skills activas que se pueden cambiar. Si dos comparten la clave, no se pueden desactivar aquí, porque afectaría a las dos.

### Instrucciones, reglas y memoria

- Se editan `CLAUDE.md`, `CLAUDE.local.md`, `.claude/CLAUDE.md` y los archivos de `rules/`.
- Avisa si un `CLAUDE.md` pasa de 200 líneas, o si `MEMORY.md` pasa de 200 líneas o 25 KB, que es lo que lee Claude Code al empezar.
- Una regla con `paths` en la cabecera solo se lee con esos archivos. Los patrones van uno por línea o separados por comas.
- Al borrar una nota de la memoria se quita también su entrada de `MEMORY.md`.

### Subagentes

Se leen de `agents/`, también en subcarpetas. Claude Code no carga, sin avisar, los que tienen una cabecera no válida o les falta un `name` válido o la `description`. SkillDeck lo indica, y avisa también de nombres repetidos, campos desconocidos, valores no válidos, falta de instrucciones y `permissionMode: bypassPermissions`.

### Permisos

Se editan las listas `deny`, `ask` y `allow` de `permissions`. Claude Code las mira en ese orden y gana la primera que coincide.

| Archivo | Alcance |
|---|---|
| `~/.claude/settings.json` | Para ti, en todos los proyectos |
| `<proyecto>/.claude/settings.json` | Para todos los que usen el proyecto |
| `<proyecto>/.claude/settings.local.json` | Solo para ti, en ese proyecto |

Avisa de las reglas que no sirven, como `Write(src/**)`, y de las que permiten demasiado: cualquier orden, programas que pueden ejecutar otra cosa (`python *`), órdenes que publican o borran, y todos los archivos.

### Contexto

Estima lo que Claude lee al empezar: los `CLAUDE.md` con los archivos que importan (hasta 4 saltos), las reglas que se leen siempre, el principio de `MEMORY.md` y el nombre y la descripción de las skills y los subagentes. Calcula unos 3,5 caracteres por token. No cuenta lo propio de Claude Code ni los servidores MCP.

## Uso de Claude Code

SkillDeck busca `claude.exe` o `claude.cmd` en el `PATH` y en `~/.local/bin`. Lo ejecuta sin ventana, con límite de tiempo y en la carpeta `claude` de sus datos, donde no hay ningún proyecto. No pide ni lee claves.

| Acción | Qué envía | Gasta cuota | Límite |
|---|---|---|---|
| Lista de integradas | El saludo inicial, sin llamar al modelo | No | 60 s |
| **Mejorar con IA** | El texto de `SKILL.md`, tus indicaciones y los avisos de la revisión | Sí | 5 min |
| **Probar qué skill se activa** | Tu petición y el nombre y la descripción de las skills activas | Sí | 5 min |
| Instalar un plugin | `claude plugin install <id> --scope user` | No | 5 min |

Las tres primeras usan `--safe-mode`, para no ejecutar hooks ni servidores MCP. **Mejorar con IA** y **Probar qué skill se activa** desactivan además las herramientas, así que Claude solo recibe y devuelve texto. Al cancelar se cierra el proceso y los que haya abierto.

## Actualizaciones

La única conexión propia de SkillDeck es **Buscar actualizaciones**: consulta la página de la última release en GitHub con el `curl.exe` de Windows. Lo hace al pulsarlo o, si activas **Ajustes > Actualizaciones**, también al abrir. No descarga nada sin preguntar.

**Actualizar ahora** descarga el archivo de la misma arquitectura y comprueba que coincide con `SHA256SUMS`. Esto detecta descargas dañadas, pero no sustituye a una firma: los dos archivos salen de la misma release.

| Versión | Cómo se actualiza |
|---|---|
| Instalada | Ejecuta el instalador con `/SILENT /relaunch=1`. `/relaunch=1` es propio de `installer/SkillDeck.iss` y vuelve a abrir SkillDeck |
| Portable | Cambia el nombre del `.exe` abierto a `.exe.old`, pone el nuevo en su sitio y lo abre. El `.old` se borra después |
| Compilada desde el código | No se actualiza sola: lleva a la página de descarga |

SkillDeck se considera instalado si tiene `unins000.exe` a su lado. Los nombres de los archivos de la release y `SHA256SUMS` no deben cambiar, porque las versiones ya instaladas los buscan así.

## Datos que guarda

| Ruta en la carpeta de datos | Contenido |
|---|---|
| `config.json` | Ajustes, etiquetas, favoritas y bloques |
| `usage.json` | Usos y tokens leídos de los registros |
| `backups/` | Historial y versiones |
| `updates/` | Descarga de una versión nueva. Se borra al volver a abrir SkillDeck |
| `claude/` | Carpeta vacía en la que se ejecuta Claude Code |

### Historial y versiones

Cada ruta tiene su carpeta en `backups/<nombre>-<hash>/`, con una copia por cambio:

```text
backups/changelog-0123456789abcdef/
├── 20261229-120000-000/
│   ├── backup.json
│   └── content/changelog/SKILL.md
└── previous.json
```

- `backup.json` lleva `source`, `reason`, `createdAt` y, en las versiones guardadas a mano, `label` con el número y la nota.
- `reason` es `edit`, `rename`, `move`, `delete`, `replace`, `restore`, `settings` o `version`.
- `previous.json` solo existe si la skill cambió de nombre o de sitio, y une los dos historiales.

Restaurar recupera los archivos de la copia y deja los que se añadieron después. Las copias no se borran solas.

### Copia de todas las skills

**Guardar copia de mis skills** crea un `.zip` con esta estructura:

```text
skilldeck.json
personal/.claude/...
projects/<proyecto>/.claude/...
claude.ai/...
```

`skilldeck.json` guarda el idioma, el tema, el orden, la ruta de cada proyecto, los bloques, y las etiquetas, favoritas y skills desactivadas. Las carpetas `.claude` conservan su estructura, así que también se pueden copiar a mano.

Al restaurar, lo que ya exista y sea distinto va a la papelera y al historial. Las etiquetas, favoritas y bloques se añaden a los que ya tienes. Las skills de `claude.ai/` son las que subiste tú y no se restauran: las descarga Claude Code.

### Escritura segura

Los archivos se escriben en un temporal de la misma carpeta y después se renombran, para que nunca queden a medias.

## Compilación

Necesitas Rust 1.95 o posterior y las herramientas de C++ de Visual Studio.

| Orden | Resultado |
|---|---|
| `cargo run` | Compila y abre la versión de desarrollo |
| `cargo build --release` | `target\release\SkillDeck.exe` |
| `cargo build --release --features portable` | El mismo ejecutable, que guarda los datos a su lado |

El ejecutable no depende de las bibliotecas de Visual C++: `.cargo/config.toml` las incluye dentro. `build.rs` le añade el icono y los datos del producto.

### Instaladores y portables

Con Inno Setup 6 y las otras arquitecturas de Rust instaladas:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

Deja en `target\dist` un instalador y un portable por arquitectura, y `SHA256SUMS`. Para una sola arquitectura, añade `-Arch x64`, `-Arch x86` o `-Arch arm64`.

El instalador no pide permisos de administrador, instala en `%LOCALAPPDATA%\Programs\SkillDeck` y nunca toca `%LOCALAPPDATA%\SkillDeck`, donde están los datos.

### Licencias de terceros

Al cambiar las dependencias, regenera los avisos con [cargo-about](https://github.com/EmbarkStudios/cargo-about):

```powershell
cargo about generate --locked -c scripts/licenses/about.toml scripts/licenses/about.hbs -o THIRD-PARTY-NOTICES.txt
```

Falla si aparece una licencia que no está admitida en `about.toml`.

## Pruebas

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

| Archivo | Qué prueba |
|---|---|
| `src/**` | Pruebas unitarias, junto a cada módulo |
| `tests/workspace.rs` | Cambios en las skills, historial y copias |
| `tests/interface.rs` | La interfaz real, sin ventana |
| `tests/claude_config.rs` | Configuración de Claude Code |
| `tests/assistant.rs` | Peticiones a un `claude` simulado |
| `tests/usage.rs`, `tests/notes.rs` | Usos, tokens y memoria |

Todas usan carpetas temporales. Algunas no se ejecutan por defecto:

| Orden | Qué hace |
|---|---|
| `cargo test --test interface renders -- --ignored` | Genera imágenes de la interfaz en `target/ui`. Necesita tarjeta gráfica |
| `cargo test --test interface realTrash -- --ignored` | Usa la papelera de Windows y retira después lo que deja |
| `cargo test --lib realGitHub -- --ignored` | Consulta GitHub y descarga la última versión, sin instalarla |
| `cargo test --test assistant realClaudeListsItsBuiltins -- --ignored` | Pide la lista al Claude Code instalado |
| `cargo test --test assistant realClaudeImprovesASample -- --ignored` | Mejora una skill de ejemplo. **Gasta cuota de tu cuenta** |

## Publicar una versión

El flujo `.github/workflows/ci.yml` actúa así:

| Cuándo | Qué hace |
|---|---|
| Pull request a `main` | Pasa las pruebas |
| Push a `main` | Pasa las pruebas y genera los instaladores y portables |
| Etiqueta `v*` | Lo anterior y, si todo va bien, crea la release en borrador |

Pasos:

1. Cambia `version` en `Cargo.toml` y ejecuta `cargo build` para actualizar `Cargo.lock`.
2. Añade la sección `## X.Y.Z - AAAA-MM-DD` en `CHANGELOG.md`. De ahí salen las notas de la release, seguidas de `scripts/release-install.md`.
3. Actualiza la versión en la insignia y en el ejemplo de `Get-FileHash` de los dos README, y repite las capturas si ha cambiado la interfaz.
4. Lleva los cambios a `main` y espera a que el CI termine bien.
5. Crea la etiqueta y súbela:

   ```powershell
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

6. Revisa el borrador en GitHub y publícalo. Debe tener seis ejecutables y `SHA256SUMS`.

El CI se detiene si la etiqueta no coincide con `Cargo.toml` o si falta algún archivo.
