<p align="center">
	<a href="README.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-238636?style=for-the-badge" alt="Español (idioma actual)" /></a>
	<a href="README.en.md"><img src="https://img.shields.io/badge/English-30363D?style=for-the-badge" alt="Read in English" /></a>
</p>

<p align="center">
	<img src="assets/logo.png" alt="Logo de SkillDeck" width="140" />
</p>

<h1 align="center">SkillDeck</h1>

<p align="center">
	<a href="https://github.com/FranciscoFdez05/SkillDeck/releases/latest"><img src="https://img.shields.io/badge/versi%C3%B3n-1.1.0-3DDC97" alt="Versión 1.1.0" /></a>
	<a href="https://github.com/FranciscoFdez05/SkillDeck/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/FranciscoFdez05/SkillDeck/ci.yml?branch=main&label=CI&logo=github" alt="Estado del CI" /></a>
	<a href="LICENSE"><img src="https://img.shields.io/badge/licencia-MIT-blue" alt="Licencia MIT" /></a>
</p>

<p align="center">
	<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 y 11" />
	<img src="https://img.shields.io/badge/arquitectura-x64%20%7C%20x86%20%7C%20ARM64-6E7681" alt="Arquitecturas x64, x86 y ARM64" />
	<img src="https://img.shields.io/badge/Rust-1.95%2B-B7410E" alt="Rust 1.95 o posterior" />
</p>

SkillDeck es un programa de escritorio para ver, crear, ordenar y mejorar tus skills de Claude Code. Muestra la lista a un lado y las propiedades y el contenido al otro. No necesita servidor ni cuenta propia, no tiene telemetría y funciona sin conexión, salvo lo que usa a Claude, la instalación de plugins y la búsqueda de actualizaciones.

> [!NOTE]
> SkillDeck es un proyecto independiente. No es un producto oficial de Anthropic ni está respaldado por esa empresa.

<p align="center">
	<img src="assets/preview.png" alt="Ventana principal de SkillDeck" width="840" />
</p>

## ✨ Características ✨

### Ver y ordenar

- **Todo en un sitio:** skills personales, de tus proyectos, de plugins y sincronizadas desde claude.ai, las que vienen dentro de Claude Code (`/init`, `/code-review`...) y los comandos antiguos. Las de plugins, claude.ai y Claude Code son de solo lectura.
- **Tus skills y las de Claude, separadas:** elige **Mis skills** o **Base de Claude** encima de la lista y, dentro de cada grupo, muestra solo las favoritas.
- **Búsqueda y filtros** por nombre, descripción, origen, estado y etiquetas. No distingue acentos.
- **Etiquetas y favoritas:** se guardan en SkillDeck, sin tocar las skills. Las favoritas salen arriba.
- **Nombres repetidos:** avisa y explica cuál usa Claude Code.
- **Usos:** cuántas veces se ha usado cada skill y cuándo, según los registros locales de Claude Code.
- **Tokens:** cuántos ha gastado cada skill en total y de media por uso, con las cifras que anota Claude Code. No incluye los subagentes.

### Crear y mejorar

- **Añadir skills:** escribe o pega el texto, o sube un `.md`, un `.txt` o un `.zip` con la carpeta completa. SkillDeck añade la cabecera que falte y propone una descripción. Si ya existe otra igual, pregunta antes de reemplazarla.
- **Gestión completa:** crear, editar, sustituir el contenido, duplicar, cambiar el nombre, copiar, mover y borrar. Lo borrado va a la papelera.
- **Activar y desactivar** sin mover la skill, con el ajuste oficial `skillOverrides`.
- **Editor con vista previa**, formulario de campos y plantillas. Solo cambia lo que tocas y conserva los campos que no conoce.
- **Revisión automática:** cabecera no válida, descripción vaga o larga, archivos que faltan y acciones delicadas que Claude podría lanzar por su cuenta.
- **Mejorar con IA:** Claude propone cambios y tú eliges cuáles aplicar.
- **Probar qué skill se activa:** escribe una petición y Claude dice cuál usaría y por qué, sin ejecutar nada.
- **Limpieza:** reúne las skills activas que no usas desde hace 60 días, las que fallan, las que repiten nombre y las que más gastan, para desactivarlas de una vez.

### Proteger y compartir

- **Historial:** copia de seguridad antes de cada cambio, con comparación y restauración.
- **Versiones:** guarda una skill como v1, v2..., con una nota, y compara o vuelve a cualquiera de ellas.
- **Importar y exportar** en `.zip`. Antes de importar enseña todos los archivos y avisa de scripts, órdenes automáticas y permisos. No ejecuta nada.
- **Copia de todas tus skills** en un solo `.zip`, sin las de Claude ni las de plugins, y restauración desde el propio programa.

### Configurar Claude Code

- **Instrucciones:** edita tus `CLAUDE.md` con bloques de ejemplo o los tuyos y crea reglas que solo se leen con ciertos archivos.
- **Memoria:** consulta el `CLAUDE.md` de cada proyecto (el que crea `/init`) y corrige o borra las notas que Claude guarda por su cuenta (las de `/memory`).
- **Subagentes:** crea y edita los personales y los de tus proyectos, con avisos si Claude Code no los va a cargar.
- **Permisos:** decide qué puede hacer Claude sin preguntar, con avisos de las reglas peligrosas y de las que no hacen nada.
- **Plugins:** activa, desactiva e instala los de los catálogos que Claude Code tenga descargados.
- **Contexto:** estima cuántos tokens ocupa lo que Claude lee al empezar cada sesión, para saber qué recortar.
- **Ajustes:** memoria automática, idioma, estilo, esfuerzo y firma de los commits.

La interfaz está en español e inglés, con tema claro y oscuro.

## 🖥 Requisitos

Para usarlo:

| Para | Necesitas |
|---|---|
| Abrir SkillDeck | Windows 10 u 11 (x64, ARM64 o x86) con OpenGL 2.0 o posterior |
| Ver las skills integradas en Claude Code | Claude Code instalado. SkillDeck lo abre un momento, sin ventana, para pedirle la lista; no gasta cuota |
| **Mejorar con IA** y **Probar qué skill se activa** | Claude Code instalado, con la sesión iniciada, y conexión a internet. Gastan cuota de tu cuenta |
| Instalar plugins | Claude Code instalado y conexión a internet |

Para compilarlo:

- [Rust](https://rustup.rs) 1.95 o posterior.
- Las herramientas de C++ de Visual Studio.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), solo para generar los instaladores.

## 📦 Guía de instalación ⚙

### Instalador (recomendado)

1. Descarga el instalador de tu equipo desde [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases/latest). Si dudas, elige el x64.
2. Ábrelo y sigue los pasos. Se instala para tu usuario, sin permisos de administrador.
3. Busca SkillDeck en el menú Inicio.

| Equipo | Instalador | Portable |
|---|---|---|
| Intel o AMD de 64 bits (lo habitual) | `win-x64-setup` | `win-x64-portable` |
| ARM de 64 bits (Snapdragon) | `win-arm64-setup` | `win-arm64-portable` |
| Intel o AMD de 32 bits | `win-x86-setup` | `win-x86-portable` |

Para actualizar, usa **Ayuda > Buscar actualizaciones > Actualizar ahora** o ejecuta el instalador nuevo. Conserva tus ajustes, etiquetas, favoritas e historial. Al desinstalar tampoco se borran.

### Portable

1. Descarga el `.exe` portable de tu equipo.
2. Ponlo en una carpeta donde puedas escribir y ábrelo.

Es un solo archivo que funciona sin instalar nada. Lo guarda todo en la carpeta `data`, a su lado. Para actualizar, usa **Ayuda > Buscar actualizaciones > Actualizar ahora**, que mantiene el nombre del archivo, o sustituye el `.exe` y conserva esa carpeta.

### Aviso de SmartScreen

Los ejecutables no están firmados, así que Windows puede mostrar un aviso: pulsa **Más información > Ejecutar de todas formas**. Para comprobar la descarga, compara este resultado con la línea de ese archivo en `SHA256SUMS`:

```powershell
Get-FileHash .\SkillDeck-1.1.0-win-x64-setup.exe
```

### Compilar desde el código

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

El programa queda en `target\release\SkillDeck.exe`. Para generar los instaladores y los portables en `target\dist`, con Inno Setup 6 instalado:

```powershell
rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

## 📋 Guía de uso 🕹

### Primeros pasos

1. Al abrirlo verás tus skills personales, las de `~/.claude/skills`.
2. Para ver las de un proyecto, entra en **Ajustes > Añadir proyecto** y elige su carpeta raíz.
3. Pulsa **Añadir skill** para crear una o subir un archivo. También puedes arrastrarlo a la ventana.
4. Pulsa **Editar** para cambiar una skill. El resto de acciones está en el menú **Skill** o con el botón derecho.

### Acciones

| Para | Haz esto |
|---|---|
| Ordenar la lista | Pulsa una cabecera |
| Marcar una favorita | Pulsa la estrella de su fila |
| Poner etiquetas | **Skill > Etiquetas** |
| Saber qué skill tiene preferencia | Pulsa **Nombre repetido** en la ficha |
| Ver el desglose de tokens | Pulsa el total en la ficha |
| Cambiar el contenido por otro | **Sustituir contenido**, en el editor o en el menú **Skill**: pega un texto o sube un `.md`, un `.txt` o un `.zip`. El `.zip` cambia la carpeta entera |
| Compartir una skill | **Skill > Exportar**. Quien la reciba la abre con **Importar** y revisa los avisos antes de confirmar |
| Consultar lo que Claude sabe de un proyecto | **Memoria de Claude** |
| Actualizar SkillDeck | **Ayuda > Buscar actualizaciones**. Si hay una versión nueva, **Actualizar ahora** la descarga de GitHub, la instala y vuelve a abrir el programa |
| Buscar versiones nuevas al abrir | **Ajustes > Actualizaciones**. Está desactivado de serie; si no lo activas, solo se consulta GitHub cuando lo pides |

| Atajo | Acción |
|---|---|
| `Ctrl+F` | Buscar |
| `Ctrl+N` | Añadir skill |
| `Ctrl+S` | Guardar en el editor |
| `F5` | Volver a leer las skills |

### El editor

<p align="center">
	<img src="assets/editor.png" alt="Editor de SkillDeck con un aviso de la revisión" width="840" />
</p>

- **Revisión** muestra los avisos y te lleva a su línea.
- **Versiones** guarda la skill tal como está, para volver a ella más adelante.
- **Historial** compara y recupera las copias automáticas.
- **Mejorar con IA** envía a Claude el texto de `SKILL.md` mediante tu Claude Code. Avisa antes de empezar, no pide ni guarda claves y no guarda nada hasta que pulses **Guardar**.

### Configurar Claude

<p align="center">
	<img src="assets/claude.png" alt="Pantalla Configurar Claude Code con el CLAUDE.md personal" width="840" />
</p>

1. Pulsa **Configurar Claude** y, en **Instrucciones**, elige **Todos los proyectos** o uno concreto.
2. Escribe tus normas o usa **Añadir bloque**, y guarda. Claude Code las leerá en la próxima sesión.
3. Para reutilizar unas normas, selecciónalas y elige **Añadir bloque > Crear bloque con la selección**.
4. Para que valgan solo con algunos archivos, pulsa **Nueva regla** e indica cuáles, por ejemplo `*.rs`. Claude las lee al abrir o cambiar uno de esos archivos con sus herramientas.
5. En **Contexto** verás qué ocupa más en cada sesión. Pulsa un elemento para ir a él.

### Limpieza y prueba

- **Herramientas > Limpieza** propone qué desactivar, con las que no usas ya marcadas. Con menos de 60 días de registros, mira desde que empiezan; con menos de una semana, no propone ninguna por falta de uso. No borra nada: para recuperar una, filtra por **Desactivadas** y actívala.
- **Herramientas > Probar qué skill se activa** envía a Claude tu petición y el nombre y la descripción de tus skills activas.

### Copia de seguridad

1. Elige **Archivo > Guardar copia de mis skills**. Incluye tus skills, subagentes, favoritas, etiquetas, qué skills están desactivadas, tus bloques para `CLAUDE.md`, el idioma, el tema y el orden de la lista. No incluye las versiones ni el historial.
2. Para recuperarla, elige **Archivo > Restaurar copia**. Verás qué falta y qué ha cambiado, y eliges qué restaurar.
3. Si un proyecto ya no está donde estaba, indica su carpeta.

### Ajustes

| Ajuste | Valor por defecto |
|---|---|
| Idioma | Español si Windows está en español; inglés si no |
| Tema | Claro |
| Proyectos | Ninguno |
| Orden de la lista | Por nombre |
| Carpeta de Claude Code | `~/.claude`, o la de `CLAUDE_CONFIG_DIR` |
| Carpeta de datos | `%LOCALAPPDATA%\SkillDeck`, o `data` junto al `.exe` en la versión portable |

Para probarlo sin tocar tus skills, usa otras carpetas:

```powershell
SkillDeck.exe --claude-dir C:\prueba\claude --data-dir C:\prueba\datos
```

### Limitaciones

- Las copias de seguridad no se borran solas.
- Las cifras de **Contexto** son aproximadas. La exacta la da `/context` en Claude Code.
- **Probar qué skill se activa** es una predicción: en una sesión real Claude puede elegir otra.
- Las skills de claude.ai no se restauran desde una copia, porque las descarga Claude Code.
- **Restaurar copia** admite hasta 500 MB sin comprimir.
- La versión portable no crea accesos directos y no comparte ajustes, etiquetas ni historial con la instalada.
- La portable lleva los datos de SkillDeck, no tus skills: muestra las del equipo donde la abras. La lista de proyectos, sus etiquetas y favoritas y todo el historial dependen de las rutas, así que en otro equipo pueden no coincidir. Las etiquetas y favoritas de tus skills personales sí se mantienen.

### Problemas frecuentes

| Problema | Solución |
|---|---|
| Aparece «Sin datos de uso» | No hay registros de Claude Code o SkillDeck no entiende su formato |
| Los usos antiguos no cuadran con Claude Code | Claude Code borra sus registros a los 30 días si no lo cambias; SkillDeck conserva el recuento de lo que ya leyó |
| No salen las skills integradas | Comprueba que Claude Code está instalado y pulsa `F5` |
| La copia pasa de 500 MB | Descomprímela y copia `personal\.claude` en `~/.claude` y cada carpeta de `projects` en su proyecto |

### Documentación

- [Documentación completa](DOCUMENTACION.md)
- [Historial de cambios](CHANGELOG.md)

## 🤝 Contribuciones 🤝

Las propuestas y los avisos de errores son bienvenidos en [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Antes de enviar un cambio, pasa las mismas comprobaciones que el CI:

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas usan carpetas temporales y no tocan tus skills.

Para publicar una versión se cambia el número en `Cargo.toml`, se añade su sección en `CHANGELOG.md` y se sube la etiqueta `vX.Y.Z`. El CI genera los archivos y crea la release en borrador, que se revisa y se publica a mano. Los pasos completos están en la [documentación](DOCUMENTACION.md#publicar-una-versión).

## 📜 Licencia

[MIT](LICENSE). Los avisos de los componentes incluidos están en [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) y en **Ayuda > Licencias**.

---

<p align="center">Developed with ❤ by <a href="https://github.com/FranciscoFdez05">Francisco</a></p>
