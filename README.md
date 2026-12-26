<div align="center">

**Español** · [English](README.en.md)

<img src="assets/logo.png" alt="Logo de SkillDeck" width="128">

# SkillDeck

![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![MIT](https://img.shields.io/badge/Licencia-MIT-4A3ED6)](LICENSE)

</div>

Programa de escritorio para ver, crear, ordenar y mejorar tus skills de Claude Code en una galería de tarjetas. Es un único `.exe` sin servidor, sin cuentas propias y sin telemetría. Funciona sin conexión, salvo la mejora con IA.

> [!NOTE]
> SkillDeck es un proyecto independiente. No es un producto oficial de Anthropic ni está respaldado por esa empresa.

![Galería de SkillDeck](assets/screenshot-es.png)

## ✨ Características ✨

- **Todo en un sitio:** skills personales, de tus proyectos, de plugins y sincronizadas desde claude.ai, además de los comandos antiguos. Las de plugins y claude.ai son de solo lectura.
- **Búsqueda y filtros** por nombre, descripción, origen, estado y etiquetas.
- **Etiquetas y favoritas:** ponle a cada skill las etiquetas que quieras y marca tus favoritas para verlas arriba. Se guardan en SkillDeck, sin tocar las skills.
- **Nombres repetidos:** avisa y explica cuál usa Claude Code.
- **Añadir skills:** escribe o pega el texto, o sube un `.md`, un `.txt` o un `.zip` con la carpeta completa. SkillDeck añade la cabecera que falte y propone una descripción. Si ya existe otra igual, pregunta antes de reemplazarla.
- **Gestión completa:** crear, editar, duplicar, cambiar el nombre, copiar, mover y borrar. Lo borrado va a la papelera.
- **Usos:** cuántas veces se ha usado cada skill y cuándo, según los registros locales de Claude Code. Si no los entiende, muestra «Sin datos de uso».
- **Revisión antes de importar:** enseña todos los archivos y avisa de scripts, órdenes automáticas y permisos. No ejecuta nada. También exporta tus skills en `.zip`.
- **Activar y desactivar** sin mover la skill, con el ajuste oficial `skillOverrides`.
- **Editor con vista previa**, formulario de campos y plantillas. Solo cambia lo que tocas y conserva los campos que no conoce.
- **Revisión automática:** cabecera no válida, descripción vaga o larga, archivos que faltan y acciones delicadas que Claude podría lanzar por su cuenta.
- **Mejorar con IA:** Claude propone cambios y tú eliges cuáles aplicar.
- **Historial:** copia de seguridad antes de cada cambio, con comparación y restauración.
- **Español e inglés**, con tema oscuro y claro.

## 🖥 Requisitos

- Windows 10 u 11 de 64 bits, con OpenGL 2.0 o posterior.
- Solo para **Mejorar con IA**: Claude Code instalado, con la sesión iniciada y conexión a internet.
- Para compilarlo: [Rust](https://rustup.rs) 1.95 o posterior y las herramientas de C++ de Visual Studio.

## 📦 Guía de instalación ⚙

Descarga el `.exe` desde [Releases](https://github.com/FranciscoFdez05/SkillDeck/releases) y ábrelo. No necesita instalación.

Si prefieres compilarlo:

```powershell
git clone https://github.com/FranciscoFdez05/SkillDeck.git
cd SkillDeck
cargo build --release
```

El programa queda en `target\release\SkillDeck.exe`.

## 📋 Guía de uso 🕹

1. Al abrirlo verás tus skills personales, las de `~/.claude/skills`.
2. Para ver las de un proyecto, entra en **Ajustes > Añadir proyecto** y elige su carpeta raíz.
3. Pulsa **Añadir skill** para crear una o subir un archivo. También puedes arrastrarlo a la ventana.
4. Pulsa **Editar** para cambiar una skill, o el botón de los tres puntos para el resto de acciones.
5. Si aparece **Nombre repetido**, púlsalo para saber cuál tiene preferencia.
6. En el editor, abre **Revisión** para ver los avisos e **Historial** para comparar o recuperar una versión anterior.
7. **Mejorar con IA** envía el texto de `SKILL.md` a Claude mediante tu Claude Code y gasta cuota de tu cuenta. Te avisa antes de empezar, no pide ni guarda claves y no guarda nada hasta que pulses **Guardar**.
8. Para compartir una skill, elige **Exportar** en el menú de los tres puntos. **Importar** abre directamente un archivo recibido: revisa los avisos antes de confirmar.
9. Pulsa la estrella de una tarjeta para hacerla favorita y elige **Etiquetas** en su menú para clasificarla.

| Atajo | Acción |
|---|---|
| `Ctrl+F` | Buscar |
| `Ctrl+N` | Añadir skill |
| `Ctrl+S` | Guardar en el editor |
| `F5` | Volver a leer las skills |

Los ajustes y las copias de seguridad se guardan en `%LOCALAPPDATA%\SkillDeck`. Las copias no se borran solas. Ahí se guarda también el recuento de usos, porque Claude Code borra sus registros a los 30 días si no lo cambias.

Para probarlo sin tocar tus skills, usa otras carpetas:

```powershell
SkillDeck.exe --claude-dir C:\prueba\claude --data-dir C:\prueba\datos
```

## 🤝 Contribuciones 🤝

Las propuestas y los avisos de errores son bienvenidos en [Issues](https://github.com/FranciscoFdez05/SkillDeck/issues). Antes de enviar un cambio, ejecuta `cargo test`; las pruebas usan carpetas temporales y no tocan tus skills.

## 📜 Licencia

[MIT](LICENSE)

La fuente Schibsted Grotesk usa la licencia [OFL 1.1](assets/fonts/OFL.txt).

---

<div align="center">

Developed with ❤ by [Francisco](https://github.com/FranciscoFdez05)

</div>
