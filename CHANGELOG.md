# Registro de cambios

## 0.8.0 - 2026-12-26

Primera versión publicada de SkillDeck, un programa de escritorio para ver, crear, ordenar y mejorar tus skills de Claude Code. Funciona sin conexión, salvo la mejora con IA, y no tiene telemetría.

### Añadido

- Lista de todas tus skills en una sola ventana: las personales, las de los proyectos que añadas, las de plugins, las sincronizadas desde claude.ai y los comandos antiguos. Las de plugins y claude.ai son de solo lectura.
- Botones «Mis skills», «Base de Claude» y «Favoritas» encima de la lista, búsqueda por nombre y descripción que no distingue acentos, y filtros por origen, estado y etiquetas.
- Etiquetas y favoritas. Se guardan en SkillDeck, sin modificar las skills.
- Aviso «Nombre repetido» cuando dos skills se llaman igual, con la explicación de cuál usa Claude Code.
- «Añadir skill»: escribe o pega el texto, parte de una plantilla o sube un `.md`, un `.txt` o un `.zip`. También puedes arrastrar el archivo a la ventana. Si ya existe otra con ese nombre, pregunta antes de reemplazarla.
- Crear, editar, duplicar, cambiar el nombre, copiar, mover y borrar. Lo borrado va a la papelera de Windows.
- Activar y desactivar una skill sin moverla de sitio, con el ajuste oficial `skillOverrides` de Claude Code.
- Editor con vista previa y formulario de campos. Conserva los campos que no conoce y avisa si el archivo ha cambiado por fuera antes de guardar.
- Pestaña «Revisión»: detecta cabeceras no válidas, descripciones vagas o largas, archivos que faltan y acciones delicadas que Claude podría lanzar por su cuenta.
- «Mejorar con IA»: Claude propone cambios y tú aceptas o rechazas cada uno. Usa tu Claude Code y gasta cuota de tu cuenta; avisa antes de empezar.
- «Versiones»: guarda una skill como v1, v2..., con una nota, y vuelve a cualquiera de ellas.
- «Historial»: copia de seguridad automática antes de cada cambio, con comparación y restauración.
- Usos de cada skill, con su fecha, y tokens gastados en total y de media por uso, según los registros locales de Claude Code. Si no entiende los registros, muestra «Sin datos de uso» en vez de una cifra aproximada.
- «Herramientas > Limpieza»: reúne las skills activas que no usas desde hace 60 días, las que fallan, las que repiten nombre y las que más gastan, para desactivarlas de una vez. No borra nada.
- Importar y exportar skills en `.zip`. Antes de importar enseña todos los archivos y avisa de scripts, órdenes automáticas y permisos. No ejecuta nada.
- «Archivo > Guardar copia de mis skills» y «Restaurar copia»: guarda todas tus skills, etiquetas y favoritas en un solo `.zip` y deja elegir qué recuperar.
- Español e inglés, con tema claro y oscuro.
- «Ayuda > Licencias»: muestra la licencia de SkillDeck y las de los componentes que incluye.
- Instalador (`SkillDeck-0.8.0-win-x64-setup.exe`): no necesita permisos de administrador, crea el acceso en el menú Inicio y, si quieres, un icono en el escritorio. Al actualizar o desinstalar conserva tus datos.
- Portable (`SkillDeck-0.8.0-win-x64-portable.exe`): un solo archivo que funciona sin instalar nada y guarda sus datos en la carpeta `data`, a su lado.
- Versiones para equipos ARM (`win-arm64`) y para Windows de 32 bits (`win-x86`), también con instalador y portable.

### Instalación

Necesitas Windows 10 u 11. Descarga un solo archivo, según tu equipo:

| Equipo | Instalador (recomendado) | Portable |
|---|---|---|
| Intel o AMD de 64 bits (lo habitual) | `SkillDeck-0.8.0-win-x64-setup.exe` | `SkillDeck-0.8.0-win-x64-portable.exe` |
| ARM de 64 bits (Snapdragon) | `SkillDeck-0.8.0-win-arm64-setup.exe` | `SkillDeck-0.8.0-win-arm64-portable.exe` |
| Intel o AMD de 32 bits | `SkillDeck-0.8.0-win-x86-setup.exe` | `SkillDeck-0.8.0-win-x86-portable.exe` |

1. Instalador: ábrelo, sigue los pasos y busca SkillDeck en el menú Inicio.
2. Portable: guárdalo en una carpeta donde puedas escribir y ábrelo.

Los ejecutables no están firmados. Si Windows muestra un aviso de SmartScreen, pulsa «Más información» y «Ejecutar de todas formas».

Para comprobar la descarga, ejecuta esto en PowerShell y compara el resultado con la línea de ese archivo en `SHA256SUMS`:

```powershell
Get-FileHash .\SkillDeck-0.8.0-win-x64-setup.exe
```
