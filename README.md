<div align="center">

**Español** · [English](README.en.md)

<img src="assets/logo.png" alt="Logo de SkillDeck" width="128">

# SkillDeck

![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![MIT](https://img.shields.io/badge/Licencia-MIT-4A3ED6)](LICENSE)

</div>

Programa de escritorio para ver, crear, ordenar y mejorar tus skills de Claude Code. Muestra la lista a un lado y las propiedades y el contenido al otro. Se instala en Windows o se usa en versión portable, sin servidor, sin cuentas propias y sin telemetría. Funciona sin conexión, salvo lo que usa a Claude, la instalación de plugins y la búsqueda de actualizaciones.

> [!NOTE]
> SkillDeck es un proyecto independiente. No es un producto oficial de Anthropic ni está respaldado por esa empresa.

![Ventana de SkillDeck](assets/screenshot-es.png)

## ✨ Características ✨

- **Todo en un sitio:** skills personales, de tus proyectos, de plugins y sincronizadas desde claude.ai, las que vienen dentro de Claude Code (`/init`, `/code-review`...) y los comandos antiguos. Las de plugins, claude.ai y Claude Code son de solo lectura.
- **Tus skills y las de Claude, separadas:** elige **Mis skills** o **Base de Claude** encima de la lista y, dentro de cada grupo, muestra solo las favoritas.
- **Búsqueda y filtros** por nombre, descripción, origen, estado y etiquetas.
- **Etiquetas y favoritas:** ponle a cada skill las etiquetas que quieras y marca tus favoritas para verlas arriba. Se guardan en SkillDeck, sin tocar las skills.
- **Nombres repetidos:** avisa y explica cuál usa Claude Code.
- **Añadir skills:** escribe o pega el texto, o sube un `.md`, un `.txt` o un `.zip` con la carpeta completa. SkillDeck añade la cabecera que falte y propone una descripción. Si ya existe otra igual, pregunta antes de reemplazarla.
- **Gestión completa:** crear, editar, sustituir el contenido por otro, duplicar, cambiar el nombre, copiar, mover y borrar. Lo borrado va a la papelera.
- **Usos:** cuántas veces se ha usado cada skill y cuándo, según los registros locales de Claude Code. Si no los entiende, muestra «Sin datos de uso».
- **Tokens:** cuántos ha gastado cada skill en total y de media por uso, con las cifras que anota Claude Code. Pulsa el total en la ficha para ver el desglose. No incluye los subagentes.
- **Configurar Claude Code:** edita tus `CLAUDE.md` (cómo debe actuar, escribir las clases, comentar...) con bloques de ejemplo o los tuyos, crea reglas que solo se leen con ciertos archivos, corrige o borra las notas de la memoria, gestiona los plugins y cambia los ajustes más útiles. Con copia previa.
- **Subagentes:** crea y edita los personales y los de tus proyectos, con avisos si Claude Code no los va a cargar.
- **Permisos:** decide qué puede hacer Claude sin preguntar, con avisos de las reglas peligrosas y de las que no hacen nada.
- **Contexto:** estima cuántos tokens ocupa lo que Claude lee al empezar cada sesión, para saber qué recortar.
- **Memoria de Claude:** elige un proyecto y consulta su `CLAUDE.md` (el que crea `/init`) y las notas que Claude guarda por su cuenta (las de `/memory`).
- **Limpieza:** reúne las skills activas que no usas desde hace 60 días, las que fallan, las que repiten nombre y las que más gastan, para desactivarlas de una vez.
- **Revisión antes de importar:** enseña todos los archivos y avisa de scripts, órdenes automáticas y permisos. No ejecuta nada. También exporta tus skills en `.zip`.
- **Activar y desactivar** sin mover la skill, con el ajuste oficial `skillOverrides`.
- **Editor con vista previa**, formulario de campos y plantillas. Solo cambia lo que tocas y conserva los campos que no conoce.
- **Revisión automática:** cabecera no válida, descripción vaga o larga, archivos que faltan y acciones delicadas que Claude podría lanzar por su cuenta.
- **Mejorar con IA:** Claude propone cambios y tú eliges cuáles aplicar.
- **Probar qué skill se activa:** escribe una petición y Claude dice cuál usaría y por qué, sin ejecutar nada.
- **Versiones:** guarda una skill como v1, v2..., con una nota, y compara o vuelve a cualquiera de ellas.
- **Historial:** copia de seguridad antes de cada cambio, con comparación y restauración.
- **Copia de todas tus skills** en un solo `.zip`, sin las de Claude ni las de plugins, y restauración desde el propio programa.
- **Español e inglés**, con tema claro y oscuro.

## 🖥 Requisitos

- Windows 10 u 11 (x64, ARM64 o x86), con OpenGL 2.0 o posterior.
- Para ver las skills integradas en Claude Code: Claude Code instalado. SkillDeck lo abre un momento, sin ventana, para pedirle la lista; no gasta cuota.
- Solo para **Mejorar con IA** y **Probar qué skill se activa**: Claude Code instalado, con la sesión iniciada y conexión a internet.
- Para instalar plugins: Claude Code instalado y conexión a internet.
- Para compilarlo: [Rust](https://rustup.rs) 1.95 o posterior y las herramientas de C++ de Visual Studio.

## 📦 Guía de instalación ⚙

Descarga desde [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases/latest) el archivo que corresponda a tu equipo. Si dudas, elige el instalador x64.

| Equipo | Instalador | Portable |
|---|---|---|
| Intel o AMD de 64 bits (lo habitual) | `win-x64-setup` | `win-x64-portable` |
| ARM de 64 bits (Snapdragon) | `win-arm64-setup` | `win-arm64-portable` |
| Intel o AMD de 32 bits | `win-x86-setup` | `win-x86-portable` |

- **Instalador**, lo recomendado. Se instala para tu usuario, sin permisos de administrador, y aparece en el menú Inicio. Para actualizar, ejecuta el instalador nuevo: conserva tus ajustes, etiquetas, favoritas e historial. Al desinstalar tampoco se borran.
- **Portable:** un solo `.exe` que funciona sin instalar nada. Ponlo en una carpeta donde puedas escribir y ábrelo. Lo guarda todo en la carpeta `data`, a su lado.

Los ejecutables no están firmados, así que Windows puede mostrar un aviso de SmartScreen: pulsa **Más información > Ejecutar de todas formas**. Para comprobar la descarga, compara el resultado de `Get-FileHash <archivo>` con el archivo `SHA256SUMS`.

Limitaciones de la versión portable:

- No crea accesos directos ni se actualiza sola: para actualizar, sustituye el `.exe` y conserva la carpeta `data`.
- No comparte ajustes, etiquetas ni historial con la versión instalada.
- Lleva los datos de SkillDeck, no tus skills: muestra las del equipo donde la abras.
- La lista de proyectos, sus etiquetas y favoritas y todo el historial dependen de las rutas. En otro equipo pueden no coincidir. Las etiquetas y favoritas de tus skills personales sí se mantienen.

Si prefieres compilarlo:

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

El programa queda en `target\release\SkillDeck.exe`. Para generar los instaladores y los portables en `target\dist`, instala [Inno Setup 6](https://jrsoftware.org/isinfo.php), añade las otras arquitecturas con `rustup target add i686-pc-windows-msvc aarch64-pc-windows-msvc` y ejecuta:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

## 📋 Guía de uso 🕹

1. Al abrirlo verás tus skills personales, las de `~/.claude/skills`.
2. Para ver las de un proyecto, entra en **Ajustes > Añadir proyecto** y elige su carpeta raíz.
3. Pulsa **Añadir skill** para crear una o subir un archivo. También puedes arrastrarlo a la ventana.
4. Pulsa **Editar** para cambiar una skill. Con **Sustituir contenido**, en el editor o en el menú **Skill**, puedes pegar un texto nuevo o subir un `.md`, un `.txt` o un `.zip`; el `.zip` cambia la carpeta entera. Usa el menú **Skill** (o el botón derecho) para el resto de acciones.
5. Si aparece **Nombre repetido**, púlsalo para saber cuál tiene preferencia.
6. En el editor, abre **Revisión** para ver los avisos, **Versiones** para guardar la skill tal como está y volver a ella más adelante, e **Historial** para comparar o recuperar las copias automáticas. **Guardar copia de mis skills** no incluye las versiones ni el historial.
7. **Mejorar con IA** envía el texto de `SKILL.md` a Claude mediante tu Claude Code y gasta cuota de tu cuenta. Te avisa antes de empezar, no pide ni guarda claves y no guarda nada hasta que pulses **Guardar**.
8. Para compartir una skill, elige **Exportar** en el menú **Skill**. **Importar** abre directamente un archivo recibido: revisa los avisos antes de confirmar.
9. Pulsa la estrella de una fila para hacerla favorita y elige **Etiquetas** en el menú **Skill** para clasificarla. Pulsa una cabecera de la lista para ordenar por ella.
10. Para guardar todas tus skills, elige **Archivo > Guardar copia de mis skills**. Incluye también tus subagentes, favoritas, etiquetas, qué skills están desactivadas, tus bloques para `CLAUDE.md`, el idioma, el tema y el orden de la lista.
11. Para recuperarlas, elige **Archivo > Restaurar copia**. Verás qué falta y qué ha cambiado, y eliges qué restaurar. Si un proyecto ya no está donde estaba, indica su carpeta. Las de claude.ai no se restauran, porque las descarga Claude Code. Admite copias de hasta 500 MB sin comprimir; si la tuya es mayor, descomprímela y copia `personal\.claude` en `~/.claude` y cada carpeta de `projects` en su proyecto.
12. Para desactivar lo que sobra, elige **Herramientas > Limpieza**. Vienen marcadas las que no usas. Si hay menos de 60 días de registros, se mira desde que empiezan, y con menos de una semana no se propone ninguna por falta de uso. No borra nada. Para recuperar una, busca con el estado **Desactivadas** y actívala.
13. Para decirle a Claude cómo trabajar, pulsa **Configurar Claude**. En **Instrucciones**, elige **Todos los proyectos** o uno concreto, escribe tus normas o usa **Añadir bloque**, y guarda. Claude Code las leerá en la próxima sesión. **Historial** recupera las copias anteriores.
14. Para reutilizar tus normas, selecciónalas y elige **Añadir bloque > Crear bloque con la selección**; se guardan en los ajustes de SkillDeck. Para que unas normas valgan solo para algunos archivos, pulsa **Nueva regla** e indica cuáles, por ejemplo `*.rs`. Claude las lee al abrir o cambiar uno de esos archivos con sus herramientas.
15. Para saber si una descripción funciona, elige **Herramientas > Probar qué skill se activa** y escribe una petición. Envía a Claude la petición y el nombre y la descripción de tus skills activas, y gasta cuota. Es una predicción: en una sesión real puede elegir otra.
16. Para reducir lo que se gasta en cada sesión, abre **Configurar Claude > Contexto**. Pulsa un elemento para ir a él. Las cifras son aproximadas; la exacta la da `/context` en Claude Code.
17. Para saber si hay una versión nueva, elige **Ayuda > Buscar actualizaciones**. Consulta GitHub solo en ese momento.

| Atajo | Acción |
|---|---|
| `Ctrl+F` | Buscar |
| `Ctrl+N` | Añadir skill |
| `Ctrl+S` | Guardar en el editor |
| `F5` | Volver a leer las skills |

Los ajustes y las copias de seguridad se guardan en `%LOCALAPPDATA%\SkillDeck`, o en `data` en la versión portable. Las copias no se borran solas. Ahí se guarda también el recuento de usos y tokens, porque Claude Code borra sus registros a los 30 días si no lo cambias.

Para probarlo sin tocar tus skills, usa otras carpetas:

```powershell
SkillDeck.exe --claude-dir C:\prueba\claude --data-dir C:\prueba\datos
```

## 🤝 Contribuciones 🤝

Las propuestas y los avisos de errores son bienvenidos en [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Antes de enviar un cambio, ejecuta `cargo test`; las pruebas usan carpetas temporales y no tocan tus skills.

## 📜 Licencia

[MIT](LICENSE). Los avisos de los componentes incluidos están en [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) y en **Ayuda > Licencias**.

---

<div align="center">

Developed with ❤ by [Francisco](https://github.com/FranciscoFdez05)

</div>
