# Tecnicom Browser 0.2.0 (experimental)

Navegador portable Windows x64 en Rust + Tao + Wry/WebView2.

## Cambios

- Barra de direcciones y búsqueda siempre visible.
- Pestañas con botón +, selección y cierre.
- Atrás, adelante, recarga e inicio.
- Favoritos con estrella, listado y eliminación.
- Guardado de favoritos en `Datos/favoritos.json` junto al ejecutable.
- Interfaz adaptable al tema claro/oscuro de Windows.

## Compilación sin instalar herramientas locales

Subir los archivos a la raíz del repositorio GitHub, incluyendo `.github/workflows/windows.yml`. GitHub Actions compila y adjunta el ZIP portable en Artifacts. Para un prerelease, crear la etiqueta `v0.2.0`.

## Limitaciones de esta versión

- No ha sido compilada ni ejecutada en Windows en este entorno: la compilación real se verificará en GitHub Actions.
- La barra refleja las URLs introducidas por el usuario; aún no se sincroniza con redirecciones ni navegación por enlaces internos de las páginas.
- Los títulos de pestañas son genéricos, no se extrae el título HTML.
- No hay aún gestor de descargas, bloqueo de publicidad ni modo privado.
- WebView2 Runtime debe estar disponible en Windows.
- Los datos portables deben ubicarse en una carpeta con permiso de escritura.

## Seguridad

El navegador bloquea la navegación manual a esquemas no HTTP(S). Las páginas web se procesan mediante el motor WebView2 del sistema. No se ha realizado auditoría de seguridad.
