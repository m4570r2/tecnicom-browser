# Tecnicom Browser

Navegador experimental para Windows, desarrollado en **Rust + WebView2**. Proyecto independiente de Tecnicom QR y del SaaS.

## Estado: 0.1.0 experimental

Esta versión es un **prototipo**, no un navegador listo para uso diario. No se ha verificado todavía la compilación en GitHub Actions.

### Implementado en el código
- Ventana de navegación WebView2 y página de inicio.
- Entrada de URL o búsqueda mediante diálogo (`Ctrl+L`).
- Recargar (`Ctrl+R`), retroceder/avanzar (`Alt+←/→`) e inicio (`Ctrl+H`).
- Compilación Windows x64 en GitHub Actions, artefacto ZIP y release preliminar mediante tag.

### Pendiente (no implementado)
- Barra de direcciones visible, pestañas, favoritos, historial administrable, descargas, navegación privada.
- Bloqueo de anuncios/rastreadores tipo uBlock Origin y actualizaciones de listas.
- Perfiles realmente portables, ajustes de privacidad, actualizador, firma de código y pruebas de seguridad.

## Dependencia de ejecución

**Microsoft Edge WebView2 Runtime** debe estar instalado en Windows. Rust y Visual Studio no se instalan en el equipo del usuario: GitHub Actions compila en la nube. La distribución ZIP no garantiza portabilidad de los datos de navegación.

## Compilación con GitHub Actions

1. Crear repositorio `m4570r2/tecnicom-browser` en GitHub Manager.
2. Copiar el **contenido** del ZIP fuente directamente a ENTRADA, no la carpeta contenedora.
3. Subir a `main` y abrir **Actions → Tecnicom Browser - Windows portable → Run workflow**.
4. Descargar el ZIP desde **Artifacts** si la compilación finaliza correctamente.
5. Para publicar un prerelease, crear y subir el tag `v0.1.0` desde GitHub Manager o Git.

## Seguridad y privacidad

WebView2 emplea el motor de Microsoft Edge. No se implementa aún un bloqueador de anuncios. No se garantiza aislamiento de perfiles ni eliminación de rastros al cerrar. No utilizar esta versión experimental para operaciones sensibles.

## Licencias

El proyecto usa dependencias de terceros con sus respectivas licencias. Revisarlas antes de redistribuir.
