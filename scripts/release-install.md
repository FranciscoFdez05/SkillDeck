### Instalación

Necesitas Windows 10 u 11. Descarga un solo archivo, según tu equipo:

| Equipo | Instalador (recomendado) | Portable |
|---|---|---|
| Intel o AMD de 64 bits (lo habitual) | `SkillDeck-X.Y.Z-win-x64-setup.exe` | `SkillDeck-X.Y.Z-win-x64-portable.exe` |
| ARM de 64 bits (Snapdragon) | `SkillDeck-X.Y.Z-win-arm64-setup.exe` | `SkillDeck-X.Y.Z-win-arm64-portable.exe` |
| Intel o AMD de 32 bits | `SkillDeck-X.Y.Z-win-x86-setup.exe` | `SkillDeck-X.Y.Z-win-x86-portable.exe` |

1. Instalador: ábrelo, sigue los pasos y busca SkillDeck en el menú Inicio.
2. Portable: guárdalo en una carpeta donde puedas escribir y ábrelo.

Los ejecutables no están firmados. Si Windows muestra un aviso de SmartScreen, pulsa «Más información» y «Ejecutar de todas formas».

Para comprobar la descarga, ejecuta esto en PowerShell y compara el resultado con la línea de ese archivo en `SHA256SUMS`:

```powershell
Get-FileHash .\SkillDeck-X.Y.Z-win-x64-setup.exe
```
